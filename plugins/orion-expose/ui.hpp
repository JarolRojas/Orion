#pragma once

#include <hyprland/src/helpers/math/Math.hpp>
#include <hyprland/src/helpers/memory/Memory.hpp>
#include <hyprland/src/render/Texture.hpp>

#include <string>

struct STabBarRects {
    CBox container;
    CBox mainTab;
    CBox hiddenTab;
};

STabBarRects computeTabBarRects(double monW);
SP<Render::ITexture> makeTabBarTexture(const STabBarRects& rects, double scale, bool spanish, bool allMode, bool hiddenActive,
                                       int mainCount, int hiddenCount, int hoveredTab, const std::string& workspaceName);
SP<Render::ITexture> makeWorkspaceBadgeTexture(const std::string& workspaceName, bool spanish, double scale);
SP<Render::ITexture> makeFallbackCardTexture(const std::string& title, const std::string& appID, int widthPx, int heightPx);
SP<Render::ITexture> makeEmptyStateTexture(bool hiddenTab, bool spanish, double scale);
