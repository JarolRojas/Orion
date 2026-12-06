#pragma once

#include <hyprland/src/Compositor.hpp>
#include <hyprland/src/desktop/DesktopTypes.hpp>
#include <hyprland/src/devices/IPointer.hpp>
#include <hyprland/src/devices/IKeyboard.hpp>
#include <hyprland/src/event/EventBus.hpp>
#include <hyprland/src/helpers/math/Math.hpp>
#include <hyprland/src/helpers/memory/Memory.hpp>
#include <hyprland/src/helpers/time/Time.hpp>
#include <hyprland/src/render/Framebuffer.hpp>
#include <hyprland/src/render/Renderer.hpp>
#include <hyprland/src/render/Texture.hpp>

#include <chrono>
#include <vector>

enum class EExposeState {
    CLOSED,
    OPENING,
    OPEN,
    CLOSING,
};

struct SExposeItem {
    PHLWINDOWREF window;
    CBox origBox;
    CBox targetBox;
    SP<Render::IFramebuffer> fb;
    Vector2D fullSize;
    double padLeft = 0;
    double padTop = 0;
    double padRight = 0;
    double padBottom = 0;
    double origRounding = 12.0;
};

class COrionExpose {
  public:
    static COrionExpose& instance();

    bool inSnapshot() const;
    bool shouldOverride(PHLMONITOR monitor) const;
    void toggle();
    void onRenderPre(PHLMONITOR monitor);
    void renderOverride(Render::CRenderContext& ctx, PHLMONITOR monitor);
    void onMouseMove(Event::SCallbackInfo& info);
    void onMouseButton(const IPointer::SButtonEvent& event, Event::SCallbackInfo& info);
    void onMouseAxis(Event::SCallbackInfo& info);
    void onKeyboardKey(const IKeyboard::SKeyEvent& event, Event::SCallbackInfo& info);
    void onWindowRemoved(const PHLWINDOW& window);
    void onWorkspaceActive();
    void reset();

  private:
    COrionExpose() = default;

    void beginOpen();
    void beginClose(PHLWINDOWREF window);
    void finishClose();
    void collectWindows();
    void relayout();
    void removeWindow(const PHLWINDOW& window);
    void updateHover();
    int tileAt(const Vector2D& point) const;
    bool closeAt(const Vector2D& point) const;
    PHLWINDOW selectedWindow() const;
    void ensureCloseTextures();
    SP<Render::ITexture> makeCloseTexture(bool danger);

    EExposeState m_state = EExposeState::CLOSED;
    PHLMONITOR m_monitor;
    PHLWINDOWREF m_prevActive;
    std::vector<SExposeItem> m_items;
    decltype(Time::steadyNow()) m_animationStart;
    decltype(Time::steadyNow()) m_lastToggle = Time::steadyNow() - std::chrono::seconds(1);
    decltype(Time::steadyNow()) m_lastSnapshot = Time::steadyNow() - std::chrono::seconds(1);
    double m_progress = 0.0;
    int m_hoveredIdx = -1;
    int m_selectedIdx = -1;
    bool m_hoveredClose = false;
    bool m_inSnapshot = false;
    SP<Render::ITexture> m_closeTexture;
    SP<Render::ITexture> m_closeDangerTexture;
};
