#include "expose.hpp"

#include "layout.hpp"

#include <hyprland/src/desktop/state/FocusState.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/WindowPresentation.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/managers/SeatManager.hpp>
#include <hyprland/src/render/pass/BorderPassElement.hpp>
#include <hyprland/src/render/pass/RectPassElement.hpp>
#include <hyprland/src/render/pass/TexPassElement.hpp>
#include <hyprland/src/render/OpenGL.hpp>

#include <cairo/cairo.h>
#include <drm_fourcc.h>
#include <linux/input-event-codes.h>
#include <wayland-server-protocol.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <numeric>

namespace {
constexpr double ANIMATION_MS = 200.0;
constexpr double DEBOUNCE_MS = 220.0;
constexpr double SNAPSHOT_INTERVAL_MS = 33.0;

double elapsedMs(const decltype(Time::steadyNow())& since) {
    return std::chrono::duration<double, std::milli>(Time::steadyNow() - since).count();
}

double easeOutCubic(double value) {
    const double inverse = 1.0 - std::clamp(value, 0.0, 1.0);
    return 1.0 - inverse * inverse * inverse;
}

CBox lerpBox(const CBox& from, const CBox& to, double progress) {
    return {from.x + (to.x - from.x) * progress, from.y + (to.y - from.y) * progress,
            from.width + (to.width - from.width) * progress, from.height + (to.height - from.height) * progress};
}

CBox scaledBox(const CBox& box, double scale) {
    return CBox{box.x * scale, box.y * scale, box.width * scale, box.height * scale}.round();
}

bool contains(const CBox& box, const Vector2D& point) {
    return point.x >= box.x && point.y >= box.y && point.x < box.x + box.width && point.y < box.y + box.height;
}

bool isModifierKey(uint32_t keycode) {
    switch (keycode) {
    case KEY_LEFTMETA:
    case KEY_RIGHTMETA:
    case KEY_LEFTSHIFT:
    case KEY_RIGHTSHIFT:
    case KEY_LEFTCTRL:
    case KEY_RIGHTCTRL:
    case KEY_LEFTALT:
    case KEY_RIGHTALT:
    case KEY_CAPSLOCK:
        return true;
    default:
        return false;
    }
}
}

COrionExpose& COrionExpose::instance() {
    static COrionExpose expose;
    return expose;
}

bool COrionExpose::inSnapshot() const {
    return m_inSnapshot;
}

bool COrionExpose::shouldOverride(PHLMONITOR monitor) const {
    return m_state != EExposeState::CLOSED && monitor && monitor == m_monitor;
}

void COrionExpose::toggle() {
    if (elapsedMs(m_lastToggle) < DEBOUNCE_MS)
        return;
    if (m_state == EExposeState::CLOSED) {
        beginOpen();
        return;
    }
    if (m_state == EExposeState::CLOSING)
        return;
    beginClose(m_prevActive);
}

void COrionExpose::beginOpen() {
    m_monitor = Desktop::focusState()->monitor();
    if (!m_monitor || !m_monitor->m_activeWorkspace)
        return;
    m_prevActive = Desktop::focusState()->window();
    collectWindows();
    if (m_items.empty()) {
        m_monitor.reset();
        return;
    }
    g_pSeatManager->setKeyboardFocus(nullptr);
    g_pSeatManager->setPointerFocus(nullptr, {});
    m_state = EExposeState::OPENING;
    m_animationStart = Time::steadyNow();
    m_lastToggle = m_animationStart;
    m_lastSnapshot = Time::steadyNow() - std::chrono::seconds(1);
    m_progress = 0.0;
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    updateHover();
}

void COrionExpose::beginClose(PHLWINDOWREF window) {
    if (m_state == EExposeState::CLOSED || m_state == EExposeState::CLOSING)
        return;
    if (!window.expired())
        m_prevActive = window;
    m_state = EExposeState::CLOSING;
    m_animationStart = Time::steadyNow();
    m_lastToggle = m_animationStart;
    m_hoveredClose = false;
    if (m_monitor)
        g_pHyprRenderer->damageMonitor(m_monitor);
}

void COrionExpose::finishClose() {
    const auto window = m_prevActive.lock();
    m_state = EExposeState::CLOSED;
    m_progress = 0.0;
    for (auto& item : m_items)
        item.fb.reset();
    m_items.clear();
    m_monitor.reset();
    m_prevActive.reset();
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    g_pHyprRenderer->setCursorFromName("left_ptr", true);
    if (window) {
        Desktop::focusState()->fullWindowFocus(window, Desktop::FOCUS_REASON_DISPATCH_FOCUSWINDOW);
        Desktop::windowState()->raise(window);
    }
    g_pInputManager->simulateMouseMovement();
}

void COrionExpose::collectWindows() {
    m_items.clear();
    if (!m_monitor)
        return;
    for (const auto& window : Desktop::windowState()->windows()) {
        if (!window || !window->mapped() || window->isHidden() || window->m_workspace != m_monitor->m_activeWorkspace)
            continue;
        const CBox fullBox = window->getFullWindowBoundingBox();
        const CBox mainBox = window->getWindowMainSurfaceBox();
        const auto reserved = window->getFullWindowReservedArea();
        const CBox visibleBox = {mainBox.x - reserved.topLeft.x - m_monitor->m_position.x,
                                 mainBox.y - reserved.topLeft.y - m_monitor->m_position.y,
                                 mainBox.width + reserved.topLeft.x + reserved.bottomRight.x,
                                 mainBox.height + reserved.topLeft.y + reserved.bottomRight.y};
        SExposeItem item;
        item.window = window;
        item.origBox = visibleBox;
        item.targetBox = visibleBox;
        item.fb = nullptr;
        item.fullSize = {fullBox.width, fullBox.height};
        item.padLeft = std::max(0.0, (mainBox.x - reserved.topLeft.x) - fullBox.x);
        item.padTop = std::max(0.0, (mainBox.y - reserved.topLeft.y) - fullBox.y);
        item.padRight = std::max(0.0, (fullBox.x + fullBox.width) - (mainBox.x + mainBox.width + reserved.bottomRight.x));
        item.padBottom = std::max(0.0, (fullBox.y + fullBox.height) - (mainBox.y + mainBox.height + reserved.bottomRight.y));
        item.origRounding = std::max(0.0, static_cast<double>(window->presentation().rounding()));
        m_items.push_back(std::move(item));
    }
    std::sort(m_items.begin(), m_items.end(), [](const SExposeItem& lhs, const SExposeItem& rhs) {
        const auto& a = lhs.origBox;
        const auto& b = rhs.origBox;
        const int rowA = static_cast<int>(std::floor((a.y + a.height * 0.5) / 200.0));
        const int rowB = static_cast<int>(std::floor((b.y + b.height * 0.5) / 200.0));
        if (rowA != rowB)
            return rowA < rowB;
        const double centerA = a.x + a.width * 0.5;
        const double centerB = b.x + b.width * 0.5;
        if (centerA != centerB)
            return centerA < centerB;
        return reinterpret_cast<uintptr_t>(lhs.window.get()) < reinterpret_cast<uintptr_t>(rhs.window.get());
    });
    relayout();
}

void COrionExpose::relayout() {
    if (!m_monitor || m_items.empty())
        return;
    std::vector<Vector2D> sizes;
    sizes.reserve(m_items.size());
    for (const auto& item : m_items)
        sizes.emplace_back(item.origBox.width, item.origBox.height);
    const auto boxes = computeLayout(sizes, m_monitor->m_size.x, m_monitor->m_size.y);
    for (size_t i = 0; i < m_items.size(); ++i)
        m_items[i].targetBox = boxes[i];
    if (m_selectedIdx >= 0)
        m_selectedIdx = std::min(m_selectedIdx, static_cast<int>(m_items.size()) - 1);
    updateHover();
}

void COrionExpose::onRenderPre(PHLMONITOR monitor) {
    if (!shouldOverride(monitor))
        return;
    const double elapsed = elapsedMs(m_animationStart);
    if (m_state == EExposeState::OPENING) {
        m_progress = easeOutCubic(elapsed / ANIMATION_MS);
        if (elapsed >= ANIMATION_MS) {
            m_progress = 1.0;
            m_state = EExposeState::OPEN;
        }
    } else if (m_state == EExposeState::CLOSING) {
        m_progress = 1.0 - easeOutCubic(elapsed / ANIMATION_MS);
        if (elapsed >= ANIMATION_MS) {
            finishClose();
            return;
        }
    }

    const bool needsSnapshot = elapsedMs(m_lastSnapshot) >= SNAPSHOT_INTERVAL_MS ||
        std::any_of(m_items.begin(), m_items.end(), [](const auto& item) { return !item.window.expired() && !item.fb; });
    if (needsSnapshot) {
        m_lastSnapshot = Time::steadyNow();
        m_inSnapshot = true;
        for (auto& item : m_items) {
            const auto window = item.window.lock();
            if (window)
                item.fb = g_pHyprRenderer->makeSnapshotFB(window);
            else
                item.fb.reset();
        }
        m_inSnapshot = false;
    }
}

void COrionExpose::renderOverride(Render::CRenderContext& ctx, PHLMONITOR monitor) {
    if (!shouldOverride(monitor))
        return;
    const double scale = monitor->m_scale;
    CRectPassElement::SRectData dim;
    dim.box = {0, 0, monitor->m_size.x * scale, monitor->m_size.y * scale};
    dim.color = CHyprColor(0.05, 0.06, 0.09, 0.38F * m_progress);
    Render::IHyprRenderer::addPassElement(ctx, makeUnique<CRectPassElement>(dim));

    std::vector<int> order(m_items.size());
    std::iota(order.begin(), order.end(), 0);
    const auto priority = [this](int index) { return index == m_hoveredIdx || index == m_selectedIdx; };
    std::stable_sort(order.begin(), order.end(), [&](int a, int b) { return priority(a) < priority(b); });
    ensureCloseTextures();

    for (const int index : order) {
        auto& item = m_items[index];
        if (item.window.expired() || !item.fb || !item.fb->getTexture())
            continue;
        const CBox current = lerpBox(item.origBox, item.targetBox, m_progress);
        const double sx = current.width / std::max(1.0, item.origBox.width);
        const double sy = current.height / std::max(1.0, item.origBox.height);
        const CBox box = scaledBox(current, scale);

        CTexPassElement::SRenderData textureData;
        textureData.tex = item.fb->getTexture();
        const Vector2D texLogical = textureData.tex->m_size / scale;
        const bool isMonitorSized = std::abs(texLogical.x - monitor->m_size.x) <= 8.0 &&
            std::abs(texLogical.y - monitor->m_size.y) <= 8.0;
        if (isMonitorSized) {
            const CBox drawBox = {current.x - item.origBox.x * sx, current.y - item.origBox.y * sy,
                                  texLogical.x * sx, texLogical.y * sy};
            textureData.box = scaledBox(drawBox, scale);
        } else if (std::abs(texLogical.x - item.fullSize.x) <= 6.0 && std::abs(texLogical.y - item.fullSize.y) <= 6.0) {
            const CBox drawBox = {current.x - item.padLeft * sx, current.y - item.padTop * sy,
                                  current.width + (item.padLeft + item.padRight) * sx,
                                  current.height + (item.padTop + item.padBottom) * sy};
            textureData.box = scaledBox(drawBox, scale);
        } else {
            textureData.box = box;
        }
        textureData.a = 1.0F;
        textureData.round = 0;
        Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(textureData));

        if (priority(index)) {
            CBorderPassElement::SBorderData borderData;
            borderData.box = box;
            borderData.grad1 = Config::CGradientValueData(CHyprColor(0x8aa2ffff));
            borderData.round = static_cast<int>(std::round(item.origRounding * sx * scale));
            borderData.borderSize = std::max(2, static_cast<int>(std::round(2.0 * scale)));
            Render::IHyprRenderer::addPassElement(ctx, makeUnique<CBorderPassElement>(borderData));
        }

        if (index == m_hoveredIdx && m_progress > 0.7) {
            const auto texture = m_hoveredClose ? m_closeDangerTexture : m_closeTexture;
            if (texture) {
                CTexPassElement::SRenderData closeData;
                closeData.tex = texture;
                closeData.box = scaledBox(closeButtonBox(current), scale);
                closeData.a = static_cast<float>(m_progress);
                Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(closeData));
            }
        }
    }
    g_pHyprRenderer->damageMonitor(monitor);
}

int COrionExpose::tileAt(const Vector2D& point) const {
    for (int i = static_cast<int>(m_items.size()) - 1; i >= 0; --i) {
        if (!m_items[i].window.expired() && contains(lerpBox(m_items[i].origBox, m_items[i].targetBox, m_progress), point))
            return i;
    }
    return -1;
}

bool COrionExpose::closeAt(const Vector2D& point) const {
    return m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size()) &&
        contains(closeButtonBox(lerpBox(m_items[m_hoveredIdx].origBox, m_items[m_hoveredIdx].targetBox, m_progress)), point);
}

void COrionExpose::updateHover() {
    if (!m_monitor || m_state == EExposeState::CLOSED || m_state == EExposeState::CLOSING)
        return;
    Vector2D point = g_pInputManager->getMouseCoordsInternal();
    point.x -= m_monitor->m_position.x;
    point.y -= m_monitor->m_position.y;
    m_hoveredIdx = tileAt(point);
    m_hoveredClose = closeAt(point);
    g_pHyprRenderer->setCursorFromName(m_hoveredIdx >= 0 ? "pointer" : "left_ptr", true);
    g_pHyprRenderer->damageMonitor(m_monitor);
}

void COrionExpose::onMouseMove(Event::SCallbackInfo& info) {
    if (m_state == EExposeState::CLOSED)
        return;
    info.cancelled = true;
    updateHover();
}

void COrionExpose::onMouseButton(const IPointer::SButtonEvent& event, Event::SCallbackInfo& info) {
    if (m_state == EExposeState::CLOSED)
        return;
    info.cancelled = true;
    if (m_state == EExposeState::CLOSING || event.button != BTN_LEFT || event.state != WL_POINTER_BUTTON_STATE_PRESSED)
        return;
    updateHover();
    if (m_hoveredClose && m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size())) {
        const auto window = m_items[m_hoveredIdx].window.lock();
        if (window) {
            window->sendClose();
            removeWindow(window);
        }
    } else if (m_hoveredIdx >= 0) {
        beginClose(m_items[m_hoveredIdx].window);
    } else {
        beginClose(m_prevActive);
    }
}

void COrionExpose::onMouseAxis(Event::SCallbackInfo& info) {
    if (m_state != EExposeState::CLOSED)
        info.cancelled = true;
}

void COrionExpose::onKeyboardKey(const IKeyboard::SKeyEvent& event, Event::SCallbackInfo& info) {
    if (m_state == EExposeState::CLOSED)
        return;
    if (event.state == WL_KEYBOARD_KEY_STATE_RELEASED || isModifierKey(event.keycode))
        return;
    info.cancelled = true;
    if (m_state == EExposeState::CLOSING || event.state != WL_KEYBOARD_KEY_STATE_PRESSED)
        return;
    const auto mods = g_pInputManager->getModsFromAllKBs();
    if (event.keycode == KEY_ESC) {
        beginClose(m_prevActive);
    } else if (event.keycode == KEY_TAB && (mods & Input::HL_MODIFIER_META)) {
        if (elapsedMs(m_lastToggle) >= DEBOUNCE_MS)
            beginClose(m_prevActive);
    } else if (event.keycode == KEY_LEFT || event.keycode == KEY_RIGHT || event.keycode == KEY_UP || event.keycode == KEY_DOWN) {
        const int dx = event.keycode == KEY_LEFT ? -1 : (event.keycode == KEY_RIGHT ? 1 : 0);
        const int dy = event.keycode == KEY_UP ? -1 : (event.keycode == KEY_DOWN ? 1 : 0);
        std::vector<CBox> slots;
        slots.reserve(m_items.size());
        for (const auto& item : m_items)
            slots.push_back(item.targetBox);
        if (m_selectedIdx < 0) {
            m_selectedIdx = (m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size()))
                ? m_hoveredIdx
                : (m_items.empty() ? -1 : 0);
        } else {
            m_selectedIdx = nextSlotIndex(slots, m_selectedIdx, dx, dy);
        }
        if (m_monitor)
            g_pHyprRenderer->damageMonitor(m_monitor);
    } else if (event.keycode == KEY_ENTER || event.keycode == KEY_KPENTER) {
        if (selectedWindow())
            beginClose(selectedWindow());
        else if (m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size()))
            beginClose(m_items[m_hoveredIdx].window);
        else
            beginClose(m_prevActive);
    } else if (event.keycode == KEY_Q) {
        const int index = m_hoveredIdx >= 0 ? m_hoveredIdx : m_selectedIdx;
        if (index >= 0 && index < static_cast<int>(m_items.size())) {
            const auto window = m_items[index].window.lock();
            if (window) {
                window->sendClose();
                removeWindow(window);
            }
        }
    }
}

PHLWINDOW COrionExpose::selectedWindow() const {
    if (m_selectedIdx < 0 || m_selectedIdx >= static_cast<int>(m_items.size()))
        return nullptr;
    return m_items[m_selectedIdx].window.lock();
}

void COrionExpose::removeWindow(const PHLWINDOW& window) {
    const auto oldSize = m_items.size();
    std::erase_if(m_items, [&](const SExposeItem& item) { return item.window.lock() == window; });
    if (m_items.size() == oldSize)
        return;
    m_hoveredIdx = -1;
    m_hoveredClose = false;
    if (m_items.empty()) {
        beginClose(m_prevActive);
        return;
    }
    relayout();
}

void COrionExpose::onWindowRemoved(const PHLWINDOW& window) {
    if (m_state != EExposeState::CLOSED)
        removeWindow(window);
}

void COrionExpose::onWorkspaceActive() {
    if (m_state == EExposeState::OPEN || m_state == EExposeState::OPENING)
        beginClose(m_prevActive);
}

SP<Render::ITexture> COrionExpose::makeCloseTexture(bool danger) {
    cairo_surface_t* surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, 28, 28);
    if (cairo_surface_status(surface) != CAIRO_STATUS_SUCCESS) {
        cairo_surface_destroy(surface);
        return nullptr;
    }
    cairo_t* cairo = cairo_create(surface);
    if (danger)
        cairo_set_source_rgb(cairo, 224.0 / 255.0, 108.0 / 255.0, 117.0 / 255.0);
    else
        cairo_set_source_rgba(cairo, 18.0 / 255.0, 22.0 / 255.0, 32.0 / 255.0, 0.88);
    cairo_arc(cairo, 14, 14, 13, 0, 2.0 * M_PI);
    cairo_fill(cairo);
    cairo_set_source_rgb(cairo, 1, 1, 1);
    cairo_set_line_width(cairo, 1.8);
    cairo_set_line_cap(cairo, CAIRO_LINE_CAP_ROUND);
    cairo_move_to(cairo, 9.5, 9.5);
    cairo_line_to(cairo, 18.5, 18.5);
    cairo_move_to(cairo, 18.5, 9.5);
    cairo_line_to(cairo, 9.5, 18.5);
    cairo_stroke(cairo);
    cairo_destroy(cairo);
    cairo_surface_flush(surface);

    auto texture = g_pHyprRenderer->createTexture(surface);
    cairo_surface_destroy(surface);
    return texture;
}

void COrionExpose::ensureCloseTextures() {
    if (!m_closeTexture)
        m_closeTexture = makeCloseTexture(false);
    if (!m_closeDangerTexture)
        m_closeDangerTexture = makeCloseTexture(true);
}

void COrionExpose::reset() {
    m_state = EExposeState::CLOSED;
    m_items.clear();
    m_monitor.reset();
    m_prevActive.reset();
    m_closeTexture.reset();
    m_closeDangerTexture.reset();
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    m_inSnapshot = false;
}
