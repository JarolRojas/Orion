#include "expose.hpp"

#include <hyprland/src/plugins/PluginAPI.hpp>

extern "C" {
#include <lauxlib.h>
#include <lua.h>
}

#include <string>
#include <vector>

namespace {
HANDLE g_handle = nullptr;
CFunctionHook* g_workspaceHook = nullptr;
CFunctionHook* g_workspaceSceneHook = nullptr;
CFunctionHook* g_fullscreenHook = nullptr;
CFunctionHook* g_fullscreenSceneHook = nullptr;
std::vector<CHyprSignalListener> g_listeners;

using FRenderWorkspace = void (*)(void*, Render::CRenderContext&, PHLMONITOR, PHLWORKSPACE, const Time::steady_tp&);
using FRenderWorkspaceScene = void (*)(void*, Render::CRenderContext&, PHLMONITOR, PHLWORKSPACE, const Time::steady_tp&, Render::eSceneMode);

bool overrideRender(Render::CRenderContext& ctx, PHLMONITOR monitor) {
    auto& expose = COrionExpose::instance();
    if (expose.inSnapshot() || !expose.shouldOverride(monitor))
        return false;
    expose.renderOverride(ctx, monitor);
    return true;
}

void hkRenderWorkspaceWindows(void* thisptr, Render::CRenderContext& ctx, PHLMONITOR monitor, PHLWORKSPACE workspace,
                              const Time::steady_tp& now) {
    if (!overrideRender(ctx, monitor))
        reinterpret_cast<FRenderWorkspace>(g_workspaceHook->m_original)(thisptr, ctx, monitor, workspace, now);
}

void hkRenderWorkspaceWindowsScene(void* thisptr, Render::CRenderContext& ctx, PHLMONITOR monitor, PHLWORKSPACE workspace,
                                   const Time::steady_tp& now, Render::eSceneMode mode) {
    if (!overrideRender(ctx, monitor))
        reinterpret_cast<FRenderWorkspaceScene>(g_workspaceSceneHook->m_original)(thisptr, ctx, monitor, workspace, now, mode);
}

void hkRenderWorkspaceWindowsFullscreen(void* thisptr, Render::CRenderContext& ctx, PHLMONITOR monitor, PHLWORKSPACE workspace,
                                        const Time::steady_tp& now) {
    if (!overrideRender(ctx, monitor))
        reinterpret_cast<FRenderWorkspace>(g_fullscreenHook->m_original)(thisptr, ctx, monitor, workspace, now);
}

void hkRenderWorkspaceWindowsFullscreenScene(void* thisptr, Render::CRenderContext& ctx, PHLMONITOR monitor, PHLWORKSPACE workspace,
                                             const Time::steady_tp& now, Render::eSceneMode mode) {
    if (!overrideRender(ctx, monitor))
        reinterpret_cast<FRenderWorkspaceScene>(g_fullscreenSceneHook->m_original)(thisptr, ctx, monitor, workspace, now, mode);
}

CFunctionHook* hookRenderer(const std::string& name, bool scene, const void* callback) {
    const auto matches = HyprlandAPI::findFunctionsByName(g_handle, name);
    for (const auto& match : matches) {
        if (!match.demangled.contains(name + "("))
            continue;
        if (match.demangled.contains("eSceneMode") != scene)
            continue;
        auto* hook = HyprlandAPI::createFunctionHook(g_handle, match.address, callback);
        if (hook && hook->hook())
            return hook;
    }
    return nullptr;
}

int luaToggle(lua_State*) {
    COrionExpose::instance().toggle(EExposeMode::CURRENT_WORKSPACE);
    return 0;
}

int luaToggleAll(lua_State*) {
    COrionExpose::instance().toggle(EExposeMode::ALL_WORKSPACES);
    return 0;
}

int luaSetLanguage(lua_State* state) {
    COrionExpose::instance().setLanguage(luaL_optstring(state, 1, "en"));
    return 0;
}

void registerEvents() {
    g_listeners.emplace_back(Event::bus()->m_events.render.pre.listen([](PHLMONITOR monitor) {
        COrionExpose::instance().onRenderPre(monitor);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.input.mouse.move.listen([](Vector2D, Event::SCallbackInfo& info) {
        COrionExpose::instance().onMouseMove(info);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.input.mouse.button.listen([](IPointer::SButtonEvent event, Event::SCallbackInfo& info) {
        COrionExpose::instance().onMouseButton(event, info);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.input.mouse.axis.listen([](IPointer::SAxisEvent, Event::SCallbackInfo& info) {
        COrionExpose::instance().onMouseAxis(info);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.input.keyboard.key.listen([](IKeyboard::SKeyEvent event, Event::SCallbackInfo& info) {
        COrionExpose::instance().onKeyboardKey(event, info);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.window.close.listen([](PHLWINDOW window) {
        COrionExpose::instance().onWindowRemoved(window);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.window.destroy.listen([](PHLWINDOWREF window) {
        if (const auto locked = window.lock())
            COrionExpose::instance().onWindowRemoved(locked);
    }));
    g_listeners.emplace_back(Event::bus()->m_events.workspace.active.listen([](PHLWORKSPACE) {
        COrionExpose::instance().onWorkspaceActive();
    }));
}

void unhook(CFunctionHook*& hook) {
    if (hook)
        hook->unhook();
    hook = nullptr;
}
}

APICALL EXPORT std::string PLUGIN_API_VERSION() {
    return HYPRLAND_API_VERSION;
}

APICALL EXPORT PLUGIN_DESCRIPTION_INFO PLUGIN_INIT(HANDLE handle) {
    g_handle = handle;
    g_workspaceHook = hookRenderer("renderWorkspaceWindows", false, reinterpret_cast<void*>(&hkRenderWorkspaceWindows));
    g_workspaceSceneHook = hookRenderer("renderWorkspaceWindows", true, reinterpret_cast<void*>(&hkRenderWorkspaceWindowsScene));
    g_fullscreenHook = hookRenderer("renderWorkspaceWindowsFullscreen", false, reinterpret_cast<void*>(&hkRenderWorkspaceWindowsFullscreen));
    g_fullscreenSceneHook = hookRenderer("renderWorkspaceWindowsFullscreen", true, reinterpret_cast<void*>(&hkRenderWorkspaceWindowsFullscreenScene));
    registerEvents();

    HyprlandAPI::addLuaFunction(handle, "orion_expose", "toggle", luaToggle);
    HyprlandAPI::addLuaFunction(handle, "orion_expose", "toggle_all", luaToggleAll);
    HyprlandAPI::addLuaFunction(handle, "orion_expose", "set_language", luaSetLanguage);
    HyprlandAPI::addDispatcherV2(handle, "orion:expose", [](std::string arg) -> SDispatchResult {
        COrionExpose::instance().toggle(arg == "all" ? EExposeMode::ALL_WORKSPACES : EExposeMode::CURRENT_WORKSPACE);
        return {};
    });
    return {"Orion Expose", "Native GPU-scaled live workspace overview", "Orion", "1.0.0"};
}

APICALL EXPORT void PLUGIN_EXIT() {
    g_listeners.clear();
    COrionExpose::instance().reset();
    unhook(g_workspaceHook);
    unhook(g_workspaceSceneHook);
    unhook(g_fullscreenHook);
    unhook(g_fullscreenSceneHook);
}
