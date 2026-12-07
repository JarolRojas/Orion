#pragma once

#include "icons.hpp"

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
#include <cstdint>
#include <functional>
#include <string>
#include <vector>

enum class EExposeState {
    CLOSED,
    OPENING,
    OPEN,
    CLOSING,
};

enum class EExposeMode {
    CURRENT_WORKSPACE,
    ALL_WORKSPACES,
};

enum class EExposeTab {
    MAIN,
    HIDDEN,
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
    std::string title;
    std::string appID;
    std::string initialAppID;
    std::string workspaceName;
    int workspaceSortKey = 0;
    uint64_t stableID = 0;
    Vector2D sourceMonSize;
    SP<Render::ITexture> wsBadgeTex;
    SP<Render::ITexture> fallbackTex;
};

class COrionExpose {
  public:
    static COrionExpose& instance();

    bool inSnapshot() const;
    bool shouldOverride(PHLMONITOR monitor) const;
    void toggle(EExposeMode mode);
    void setLanguage(const std::string& lang);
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

    void beginOpen(EExposeMode mode);
    void beginClose(PHLWINDOWREF window);
    void finishClose();
    void finishCloseWithAction(std::function<void()> action);
    void activateWindow(PHLWINDOWREF window);
    void switchWorkspace(const std::string& selector);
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
    bool m_switchingWorkspace = false;
    SP<Render::ITexture> m_closeTexture;
    SP<Render::ITexture> m_closeDangerTexture;
    CExposeIconCache m_icons;
    SP<Render::ITexture> m_tabBarTex;
    std::string m_tabBarCacheKey;
    SP<Render::ITexture> m_emptyTex;
    EExposeMode m_mode = EExposeMode::CURRENT_WORKSPACE;
    EExposeTab m_tab = EExposeTab::MAIN;
    int m_mainCount = 0;
    int m_hiddenCount = 0;
    int m_hoveredTab = -1;
    std::string m_language = "en";
};
