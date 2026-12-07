#include "expose.hpp"

#include "icons.hpp"
#include "layout.hpp"
#include "ui.hpp"

#include <hyprland/src/config/shared/actions/ConfigActions.hpp>
#include <hyprland/src/desktop/state/FocusState.hpp>
#include <hyprland/src/desktop/state/WindowState.hpp>
#include <hyprland/src/desktop/view/window/WindowPresentation.hpp>
#include <hyprland/src/managers/input/InputManager.hpp>
#include <hyprland/src/managers/SeatManager.hpp>
#include <hyprland/src/render/pass/BorderPassElement.hpp>
#include <hyprland/src/render/pass/RectPassElement.hpp>
#include <hyprland/src/render/pass/TexPassElement.hpp>
#include <hyprland/src/render/OpenGL.hpp>
#include <hyprland/src/workspace/HLWorkspace.hpp>

#include <cairo/cairo.h>
#include <drm_fourcc.h>
#include <linux/input-event-codes.h>
#include <wayland-server-protocol.h>

#include <algorithm>
#include <charconv>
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

bool isHiddenWorkspace(const std::string& name) {
    return name == "special:hidden" || name.rfind("special:hidden-", 0) == 0;
}

std::string hiddenWorkspaceOwner(const std::string& name) {
    const std::string prefix = "special:hidden-";
    return name.rfind(prefix, 0) == 0 ? name.substr(prefix.size()) : "";
}

int parsePositiveInt(const std::string& value) {
    int result = 0;
    const auto [end, error] = std::from_chars(value.data(), value.data() + value.size(), result);
    return error == std::errc{} && end == value.data() + value.size() && result > 0 ? result : 0;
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

void COrionExpose::toggle(EExposeMode mode) {
    if (elapsedMs(m_lastToggle) < DEBOUNCE_MS)
        return;
    if (m_state == EExposeState::CLOSED) {
        beginOpen(mode);
        return;
    }
    if (m_state == EExposeState::CLOSING)
        return;
    if (m_mode == mode) {
        beginClose(m_prevActive);
        return;
    }
    m_mode = mode;
    m_tab = EExposeTab::MAIN;
    m_lastToggle = Time::steadyNow();
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    m_hoveredTab = -1;
    collectWindows();
}

void COrionExpose::setLanguage(const std::string& lang) {
    m_language = lang == "es" ? "es" : "en";
    m_tabBarTex.reset();
    m_tabBarCacheKey.clear();
    m_emptyTex.reset();
    for (auto& item : m_items)
        item.wsBadgeTex.reset();
    if (m_monitor)
        g_pHyprRenderer->damageMonitor(m_monitor);
}

void COrionExpose::beginOpen(EExposeMode mode) {
    m_monitor = Desktop::focusState()->monitor();
    if (!m_monitor || !m_monitor->m_activeWorkspace)
        return;
    m_prevActive = Desktop::focusState()->window();
    m_mode = mode;
    m_tab = EExposeTab::MAIN;
    collectWindows();
    if (m_mainCount == 0 && m_hiddenCount > 0) {
        m_tab = EExposeTab::HIDDEN;
        collectWindows();
    }
    if (m_mainCount == 0 && m_hiddenCount == 0) {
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
    m_hoveredTab = -1;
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
    m_hoveredTab = -1;
    if (m_monitor)
        g_pHyprRenderer->damageMonitor(m_monitor);
}

void COrionExpose::finishClose() {
    const auto window = m_prevActive.lock();
    finishCloseWithAction([window] {
        if (window) {
            Desktop::focusState()->fullWindowFocus(window, Desktop::FOCUS_REASON_DISPATCH_FOCUSWINDOW);
            Desktop::windowState()->raise(window);
        }
    });
}

void COrionExpose::finishCloseWithAction(std::function<void()> action) {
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
    m_hoveredTab = -1;
    g_pHyprRenderer->setCursorFromName("left_ptr", true);
    if (action)
        action();
    g_pInputManager->simulateMouseMovement();
}

void COrionExpose::activateWindow(PHLWINDOWREF reference) {
    const auto window = reference.lock();
    if (!window || !window->m_workspace || !m_monitor) {
        beginClose(reference);
        return;
    }
    const auto workspace = window->m_workspace;
    const auto workspaceName = workspace->addressableName();
    if (isHiddenWorkspace(workspaceName)) {
        const auto owner = hiddenWorkspaceOwner(workspaceName);
        if (m_mode == EExposeMode::ALL_WORKSPACES && !owner.empty()) {
            finishCloseWithAction([window, owner] {
                static_cast<void>(Config::Actions::moveToWorkspace(owner, false, window));
                Desktop::focusState()->fullWindowFocus(window, Desktop::FOCUS_REASON_DISPATCH_FOCUSWINDOW);
                Desktop::windowState()->raise(window);
            });
        } else {
            const auto activeWorkspace = m_monitor->m_activeWorkspace;
            finishCloseWithAction([window, activeWorkspace] {
                static_cast<void>(Config::Actions::moveToWorkspace(activeWorkspace, false, window));
                Desktop::focusState()->fullWindowFocus(window, Desktop::FOCUS_REASON_DISPATCH_FOCUSWINDOW);
                Desktop::windowState()->raise(window);
            });
        }
    } else if (workspace != m_monitor->m_activeWorkspace) {
        finishCloseWithAction([window, workspace] {
            static_cast<void>(Config::Actions::changeWorkspace(workspace));
            Desktop::focusState()->fullWindowFocus(window, Desktop::FOCUS_REASON_DISPATCH_FOCUSWINDOW);
            Desktop::windowState()->raise(window);
        });
    } else {
        beginClose(reference);
    }
}

void COrionExpose::switchWorkspace(const std::string& selector) {
    m_switchingWorkspace = true;
    static_cast<void>(Config::Actions::changeWorkspace(selector));
    m_switchingWorkspace = false;
    g_pSeatManager->setKeyboardFocus(nullptr);
    g_pSeatManager->setPointerFocus(nullptr, {});
    m_mode = EExposeMode::CURRENT_WORKSPACE;
    m_tab = EExposeTab::MAIN;
    if (m_monitor && m_monitor->m_activeWorkspace)
        m_prevActive = m_monitor->m_activeWorkspace->getLastFocusedWindow();
    else
        m_prevActive.reset();
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    m_hoveredTab = -1;
    m_lastSnapshot = Time::steadyNow() - std::chrono::seconds(1);
    collectWindows();
    if (m_monitor)
        g_pHyprRenderer->damageMonitor(m_monitor);
}

void COrionExpose::collectWindows() {
    m_items.clear();
    m_mainCount = 0;
    m_hiddenCount = 0;
    m_emptyTex.reset();
    if (!m_monitor)
        return;
    const auto activeWorkspace = m_monitor->m_activeWorkspace;
    const std::string activeHiddenName = activeWorkspace && activeWorkspace->numberedID()
        ? "special:hidden-" + std::to_string(*activeWorkspace->numberedID())
        : "";
    for (const auto& window : Desktop::windowState()->windows()) {
        if (!window || !window->mapped() || window->isHidden() || !window->m_workspace)
            continue;
        const auto workspace = window->m_workspace;
        const auto workspaceAddress = workspace->addressableName();
        const bool hidden = m_mode == EExposeMode::ALL_WORKSPACES
            ? isHiddenWorkspace(workspaceAddress)
            : workspaceAddress == activeHiddenName;
        const bool main = m_mode == EExposeMode::ALL_WORKSPACES
            ? workspace->type() == Workspace::eWorkspaceType::NORMAL
            : workspace == m_monitor->m_activeWorkspace;
        if (main)
            ++m_mainCount;
        if (hidden)
            ++m_hiddenCount;
        if ((m_tab == EExposeTab::HIDDEN) != hidden || (m_tab == EExposeTab::MAIN && !main))
            continue;

        auto windowMonitor = window->m_monitor.lock();
        if (!windowMonitor)
            windowMonitor = m_monitor;
        const CBox fullBox = window->getFullWindowBoundingBox();
        const CBox mainBox = window->getWindowMainSurfaceBox();
        const auto reserved = window->getFullWindowReservedArea();
        const CBox visibleBox = {mainBox.x - reserved.topLeft.x - windowMonitor->m_position.x,
                                 mainBox.y - reserved.topLeft.y - windowMonitor->m_position.y,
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
        item.title = window->metadata().title();
        item.appID = window->metadata().appID();
        item.initialAppID = window->metadata().initialAppID();
        item.stableID = window->metadata().stableID();
        item.workspaceSortKey = static_cast<int>(workspace->numberedID().value_or(0));
        item.workspaceName = workspace->displayName();
        if (m_mode == EExposeMode::ALL_WORKSPACES && hidden) {
            item.workspaceName = hiddenWorkspaceOwner(workspaceAddress);
            item.workspaceSortKey = parsePositiveInt(item.workspaceName);
        }
        item.sourceMonSize = windowMonitor->m_size;
        m_items.push_back(std::move(item));
    }
    std::sort(m_items.begin(), m_items.end(), [](const SExposeItem& lhs, const SExposeItem& rhs) {
        if (lhs.workspaceSortKey != rhs.workspaceSortKey)
            return lhs.workspaceSortKey < rhs.workspaceSortKey;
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
        return lhs.stableID < rhs.stableID;
    });
    relayout();
}

void COrionExpose::relayout() {
    if (!m_monitor)
        return;
    if (m_items.empty()) {
        m_selectedIdx = -1;
        updateHover();
        return;
    }
    std::vector<Vector2D> sizes;
    sizes.reserve(m_items.size());
    for (const auto& item : m_items)
        sizes.emplace_back(item.origBox.width, item.origBox.height);
    const auto boxes = computeLayout(sizes, m_monitor->m_size.x, m_monitor->m_size.y);
    for (size_t i = 0; i < m_items.size(); ++i) {
        m_items[i].targetBox = boxes[i];
        m_items[i].fallbackTex.reset();
    }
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
            if (!window) {
                item.fb.reset();
                continue;
            }
            auto windowMonitor = window->m_monitor.lock();
            if (!windowMonitor)
                windowMonitor = m_monitor;
            const auto workspace = window->m_workspace;
            const bool isSpecial = workspace && workspace->type() == Workspace::eWorkspaceType::SPECIAL;
            const bool offWorkspace = workspace &&
                (isSpecial ? windowMonitor->m_activeSpecialWorkspace != workspace : windowMonitor->m_activeWorkspace != workspace);
            auto prevActive = windowMonitor->m_activeWorkspace;
            auto prevSpecial = windowMonitor->m_activeSpecialWorkspace;
            bool prevVisible = false;
            bool prevForce = false;
            float prevAlpha = 1.0F;
            Vector2D prevOffset{};
            if (offWorkspace) {
                prevVisible = workspace->visible();
                prevForce = workspace->m_forceRendering;
                prevAlpha = workspace->m_alpha ? workspace->m_alpha->value() : 1.0F;
                prevOffset = workspace->m_renderOffset ? workspace->m_renderOffset->value() : Vector2D{};
                if (isSpecial)
                    windowMonitor->m_activeSpecialWorkspace = workspace;
                else
                    windowMonitor->m_activeWorkspace = workspace;
                workspace->setVisible(true);
                workspace->m_forceRendering = true;
                if (workspace->m_alpha)
                    workspace->m_alpha->value() = 1.0F;
                if (workspace->m_renderOffset)
                    workspace->m_renderOffset->value() = {0.0, 0.0};
            }
            const auto snapshot = g_pHyprRenderer->makeSnapshotFB(window);
            if (offWorkspace) {
                windowMonitor->m_activeWorkspace = prevActive;
                windowMonitor->m_activeSpecialWorkspace = prevSpecial;
                workspace->setVisible(prevVisible);
                workspace->m_forceRendering = prevForce;
                if (workspace->m_alpha)
                    workspace->m_alpha->value() = prevAlpha;
                if (workspace->m_renderOffset)
                    workspace->m_renderOffset->value() = prevOffset;
            }
            if (snapshot && snapshot->getTexture())
                item.fb = snapshot;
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

    const auto tabRects = computeTabBarRects(monitor->m_size.x);
    const std::string activeWsName = (m_monitor && m_monitor->m_activeWorkspace) ? m_monitor->m_activeWorkspace->displayName() : "";
    const std::string tabKey = m_language + ':' + std::to_string(static_cast<int>(m_mode)) + ':' +
        std::to_string(static_cast<int>(m_tab)) + ':' + std::to_string(m_mainCount) + ':' + std::to_string(m_hiddenCount) + ':' +
        std::to_string(m_hoveredTab) + ':' + std::to_string(scale) + ':' + activeWsName;
    if (!m_tabBarTex || tabKey != m_tabBarCacheKey) {
        m_tabBarTex = makeTabBarTexture(tabRects, scale, m_language == "es", m_mode == EExposeMode::ALL_WORKSPACES,
                                        m_tab == EExposeTab::HIDDEN, m_mainCount, m_hiddenCount, m_hoveredTab, activeWsName);
        m_tabBarCacheKey = tabKey;
    }
    if (m_tabBarTex) {
        CTexPassElement::SRenderData tabData;
        tabData.tex = m_tabBarTex;
        tabData.box = scaledBox(tabRects.container, scale);
        tabData.a = static_cast<float>(m_progress);
        Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(tabData));
    }
    if (m_items.empty()) {
        if (!m_emptyTex)
            m_emptyTex = makeEmptyStateTexture(m_tab == EExposeTab::HIDDEN, m_language == "es", scale);
        if (m_emptyTex) {
            CTexPassElement::SRenderData emptyData;
            emptyData.tex = m_emptyTex;
            emptyData.box = {(monitor->m_size.x * scale - m_emptyTex->m_size.x) * 0.5,
                             (monitor->m_size.y * scale - m_emptyTex->m_size.y) * 0.5, m_emptyTex->m_size.x, m_emptyTex->m_size.y};
            emptyData.a = static_cast<float>(m_progress);
            Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(emptyData));
        }
    }

    std::vector<int> order(m_items.size());
    std::iota(order.begin(), order.end(), 0);
    const auto priority = [this](int index) { return index == m_hoveredIdx || index == m_selectedIdx; };
    std::stable_sort(order.begin(), order.end(), [&](int a, int b) { return priority(a) < priority(b); });
    ensureCloseTextures();

    for (const int index : order) {
        auto& item = m_items[index];
        const auto window = item.window.lock();
        if (!window)
            continue;
        const CBox current = lerpBox(item.origBox, item.targetBox, m_progress);
        const double sx = current.width / std::max(1.0, item.origBox.width);
        const double sy = current.height / std::max(1.0, item.origBox.height);
        const CBox box = scaledBox(current, scale);

        CTexPassElement::SRenderData textureData;
        if (window->mapped() && item.fb && item.fb->getTexture()) {
            textureData.tex = item.fb->getTexture();
            const Vector2D texLogical = textureData.tex->m_size / scale;
            const bool isMonitorSized = std::abs(texLogical.x - item.sourceMonSize.x) <= 8.0 &&
                std::abs(texLogical.y - item.sourceMonSize.y) <= 8.0;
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
        } else {
            if (!item.fallbackTex) {
                item.fallbackTex = makeFallbackCardTexture(item.title, item.appID,
                                                           std::max(1, static_cast<int>(std::round(item.targetBox.width * scale))),
                                                           std::max(1, static_cast<int>(std::round(item.targetBox.height * scale))));
            }
            if (!item.fallbackTex)
                continue;
            textureData.tex = item.fallbackTex;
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

        if (m_mode == EExposeMode::ALL_WORKSPACES && !item.workspaceName.empty()) {
            if (!item.wsBadgeTex)
                item.wsBadgeTex = makeWorkspaceBadgeTexture(item.workspaceName, m_language == "es", scale);
            if (item.wsBadgeTex) {
                CTexPassElement::SRenderData badgeData;
                badgeData.tex = item.wsBadgeTex;
                badgeData.box = {(current.x + 10.0) * scale, (current.y + 10.0) * scale,
                                 item.wsBadgeTex->m_size.x, item.wsBadgeTex->m_size.y};
                badgeData.a = static_cast<float>(m_progress);
                Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(badgeData));
            }
        }

        if (m_progress > 0.35) {
            const CBox iconBox = scaledBox(appIconBox(current), scale);
            const auto icon = m_icons.get(item.appID, item.initialAppID, static_cast<int>(std::round(iconBox.width)));
            if (icon) {
                CTexPassElement::SRenderData iconData;
                iconData.tex = icon;
                iconData.box = iconBox;
                iconData.a = static_cast<float>(m_progress);
                Render::IHyprRenderer::addPassElement(ctx, makeUnique<CTexPassElement>(iconData));
            }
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
    const auto tabRects = computeTabBarRects(m_monitor->m_size.x);
    m_hoveredTab = contains(tabRects.mainTab, point) ? 1 : (contains(tabRects.hiddenTab, point) ? 2 : -1);
    if (m_hoveredTab >= 0) {
        m_hoveredIdx = -1;
        m_hoveredClose = false;
    } else {
        const bool stickyClose = m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size()) &&
            contains(closeButtonBox(lerpBox(m_items[m_hoveredIdx].origBox, m_items[m_hoveredIdx].targetBox, m_progress)), point);
        if (!stickyClose)
            m_hoveredIdx = tileAt(point);
        m_hoveredClose = stickyClose || closeAt(point);
    }
    g_pHyprRenderer->setCursorFromName(m_hoveredTab >= 0 || m_hoveredIdx >= 0 ? "pointer" : "left_ptr", true);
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
    if (m_hoveredTab >= 0) {
        m_tab = m_hoveredTab == 2 ? EExposeTab::HIDDEN : EExposeTab::MAIN;
        m_selectedIdx = -1;
        collectWindows();
    } else if (m_hoveredClose && m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size())) {
        const auto window = m_items[m_hoveredIdx].window.lock();
        if (window) {
            window->sendClose();
            removeWindow(window);
        }
    } else if (m_hoveredIdx >= 0) {
        activateWindow(m_items[m_hoveredIdx].window);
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
        toggle((mods & Input::HL_MODIFIER_SHIFT) ? EExposeMode::ALL_WORKSPACES : EExposeMode::CURRENT_WORKSPACE);
    } else if (event.keycode == KEY_TAB) {
        m_tab = m_tab == EExposeTab::MAIN ? EExposeTab::HIDDEN : EExposeTab::MAIN;
        m_selectedIdx = -1;
        collectWindows();
    } else if ((mods & Input::HL_MODIFIER_META) && (mods & Input::HL_MODIFIER_CTRL) &&
               (event.keycode == KEY_LEFT || event.keycode == KEY_RIGHT)) {
        switchWorkspace(event.keycode == KEY_LEFT ? "r-1" : "r+1");
    } else if ((mods & Input::HL_MODIFIER_META) && !(mods & Input::HL_MODIFIER_CTRL) && !(mods & Input::HL_MODIFIER_SHIFT) &&
               ((event.keycode >= KEY_1 && event.keycode <= KEY_9) || event.keycode == KEY_0)) {
        switchWorkspace(event.keycode == KEY_0 ? "10" : std::to_string(event.keycode - KEY_1 + 1));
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
            activateWindow(selectedWindow());
        else if (m_hoveredIdx >= 0 && m_hoveredIdx < static_cast<int>(m_items.size()))
            activateWindow(m_items[m_hoveredIdx].window);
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
    if (m_tab == EExposeTab::MAIN)
        m_mainCount = std::max(0, m_mainCount - 1);
    else if (m_tab == EExposeTab::HIDDEN)
        m_hiddenCount = std::max(0, m_hiddenCount - 1);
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
    if (m_inSnapshot || m_switchingWorkspace)
        return;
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
    m_icons.clear();
    m_tabBarTex.reset();
    m_tabBarCacheKey.clear();
    m_emptyTex.reset();
    m_hoveredIdx = -1;
    m_selectedIdx = -1;
    m_hoveredClose = false;
    m_hoveredTab = -1;
    m_mainCount = 0;
    m_hiddenCount = 0;
    m_inSnapshot = false;
    m_switchingWorkspace = false;
}
