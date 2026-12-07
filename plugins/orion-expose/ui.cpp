#include "ui.hpp"

#include <hyprland/src/render/Renderer.hpp>

#include <cairo/cairo.h>

#include <algorithm>
#include <cmath>
#include <string>

namespace {
constexpr double PI = 3.14159265358979323846;

void roundedRectangle(cairo_t* cairo, double x, double y, double width, double height, double radius) {
    const double r = std::min({radius, width * 0.5, height * 0.5});
    cairo_new_path(cairo);
    cairo_arc(cairo, x + width - r, y + r, r, -PI * 0.5, 0.0);
    cairo_arc(cairo, x + width - r, y + height - r, r, 0.0, PI * 0.5);
    cairo_arc(cairo, x + r, y + height - r, r, PI * 0.5, PI);
    cairo_arc(cairo, x + r, y + r, r, PI, PI * 1.5);
    cairo_close_path(cairo);
}

cairo_surface_t* surfaceFor(double width, double height, double scale) {
    const double safeScale = scale > 0.0 ? scale : 1.0;
    auto* surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, std::max(1, static_cast<int>(std::ceil(width * safeScale))),
                                               std::max(1, static_cast<int>(std::ceil(height * safeScale))));
    if (cairo_surface_status(surface) != CAIRO_STATUS_SUCCESS) {
        cairo_surface_destroy(surface);
        return nullptr;
    }
    return surface;
}

SP<Render::ITexture> upload(cairo_surface_t* surface) {
    if (!surface || !g_pHyprRenderer)
        return nullptr;
    return g_pHyprRenderer->createTexture(surface);
}

void selectFont(cairo_t* cairo, double size, bool bold = false) {
    cairo_select_font_face(cairo, "Inter", CAIRO_FONT_SLANT_NORMAL, bold ? CAIRO_FONT_WEIGHT_BOLD : CAIRO_FONT_WEIGHT_NORMAL);
    cairo_set_font_size(cairo, size);
}

void centeredText(cairo_t* cairo, const std::string& text, double centerX, double centerY) {
    cairo_text_extents_t extents;
    cairo_text_extents(cairo, text.c_str(), &extents);
    cairo_move_to(cairo, centerX - extents.width * 0.5 - extents.x_bearing, centerY - extents.height * 0.5 - extents.y_bearing);
    cairo_show_text(cairo, text.c_str());
}

void fitFont(cairo_t* cairo, const std::string& text, double preferredSize, double maxWidth, bool bold) {
    double size = preferredSize;
    cairo_text_extents_t extents;
    do {
        selectFont(cairo, size, bold);
        cairo_text_extents(cairo, text.c_str(), &extents);
        if (extents.width <= maxWidth)
            break;
        size -= 0.5;
    } while (size > 8.0);
}

cairo_text_extents_t measureText(const std::string& text, double size) {
    auto* surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, 1, 1);
    auto* cairo = cairo_create(surface);
    selectFont(cairo, size);
    cairo_text_extents_t extents;
    cairo_text_extents(cairo, text.c_str(), &extents);
    cairo_destroy(cairo);
    cairo_surface_destroy(surface);
    return extents;
}
}

STabBarRects computeTabBarRects(double monW) {
    constexpr double width = 360.0;
    constexpr double mainWidth = 224.0;
    const double x = (monW - width) * 0.5;
    return {{x, 44.0, width, 38.0}, {x, 44.0, mainWidth, 38.0}, {x + mainWidth, 44.0, width - mainWidth, 38.0}};
}

SP<Render::ITexture> makeTabBarTexture(const STabBarRects& rects, double scale, bool spanish, bool allMode, bool hiddenActive,
                                       int mainCount, int hiddenCount, int hoveredTab, const std::string& workspaceName) {
    const double width = std::max(1.0, rects.container.width);
    const double height = std::max(1.0, rects.container.height);
    auto* surface = surfaceFor(width, height, scale);
    if (!surface)
        return nullptr;
    auto* cairo = cairo_create(surface);
    cairo_scale(cairo, scale > 0.0 ? scale : 1.0, scale > 0.0 ? scale : 1.0);

    roundedRectangle(cairo, 0.5, 0.5, width - 1.0, height - 1.0, height * 0.5);
    cairo_set_source_rgba(cairo, 18.0 / 255.0, 22.0 / 255.0, 32.0 / 255.0, 0.80);
    cairo_fill_preserve(cairo);
    cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.12);
    cairo_set_line_width(cairo, 1.0);
    cairo_stroke(cairo);

    cairo_save(cairo);
    roundedRectangle(cairo, 0.0, 0.0, width, height, height * 0.5);
    cairo_clip(cairo);
    const double mainWidth = rects.mainTab.width;
    const double activeX = hiddenActive ? mainWidth : 0.0;
    const double activeWidth = hiddenActive ? rects.hiddenTab.width : mainWidth;
    cairo_rectangle(cairo, activeX, 1.0, activeWidth, height - 2.0);
    cairo_set_source_rgba(cairo, 138.0 / 255.0, 162.0 / 255.0, 1.0, 0.32);
    cairo_fill(cairo);
    if (hoveredTab == 1 || hoveredTab == 2) {
        cairo_rectangle(cairo, hoveredTab == 1 ? 0.0 : mainWidth, 1.0, hoveredTab == 1 ? mainWidth : rects.hiddenTab.width, height - 2.0);
        cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.055);
        cairo_fill(cairo);
    }
    cairo_restore(cairo);

    cairo_move_to(cairo, height * 0.5, 1.0);
    cairo_line_to(cairo, width - height * 0.5, 1.0);
    cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.10);
    cairo_stroke(cairo);
    cairo_move_to(cairo, mainWidth, 9.0);
    cairo_line_to(cairo, mainWidth, height - 9.0);
    cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.09);
    cairo_stroke(cairo);

    const std::string mainLabel = allMode ? std::string(spanish ? "Todos los escritorios (" : "All desktops (")
        : (!workspaceName.empty() ? std::string(spanish ? "Escritorio " : "Desktop ") + workspaceName + " ("
                                  : std::string(spanish ? "Ventanas (" : "Windows ("));
    const std::string mainText = mainLabel + std::to_string(std::max(0, mainCount)) + ")";
    const std::string hiddenText = std::string(spanish ? "Ocultas (" : "Hidden (") + std::to_string(std::max(0, hiddenCount)) + ")";
    selectFont(cairo, 13.0, true);
    cairo_set_source_rgba(cairo, 0.96, 0.97, 1.0, hiddenActive ? 0.68 : 0.96);
    centeredText(cairo, mainText, mainWidth * 0.5, height * 0.5);
    cairo_set_source_rgba(cairo, 0.96, 0.97, 1.0, hiddenActive ? 0.96 : 0.68);
    centeredText(cairo, hiddenText, mainWidth + rects.hiddenTab.width * 0.5, height * 0.5);

    cairo_destroy(cairo);
    auto texture = upload(surface);
    cairo_surface_destroy(surface);
    return texture;
}

SP<Render::ITexture> makeWorkspaceBadgeTexture(const std::string& workspaceName, bool spanish, double scale) {
    const std::string text = std::string(spanish ? "Escritorio " : "Desktop ") + workspaceName;
    const auto extents = measureText(text, 13.0);
    const double width = std::ceil(extents.width + 30.0);
    constexpr double height = 30.0;
    auto* surface = surfaceFor(width, height, scale);
    if (!surface)
        return nullptr;
    auto* cairo = cairo_create(surface);
    cairo_scale(cairo, scale > 0.0 ? scale : 1.0, scale > 0.0 ? scale : 1.0);
    roundedRectangle(cairo, 0.5, 0.5, width - 1.0, height - 1.0, height * 0.5);
    cairo_set_source_rgba(cairo, 18.0 / 255.0, 22.0 / 255.0, 32.0 / 255.0, 0.80);
    cairo_fill_preserve(cairo);
    cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.12);
    cairo_set_line_width(cairo, 1.0);
    cairo_stroke(cairo);
    selectFont(cairo, 13.0, true);
    cairo_set_source_rgba(cairo, 0.96, 0.97, 1.0, 0.92);
    centeredText(cairo, text, width * 0.5, height * 0.5);
    cairo_destroy(cairo);
    auto texture = upload(surface);
    cairo_surface_destroy(surface);
    return texture;
}

SP<Render::ITexture> makeFallbackCardTexture(const std::string& title, const std::string& appID, int widthPx, int heightPx) {
    if (widthPx <= 0 || heightPx <= 0)
        return nullptr;
    auto* surface = surfaceFor(widthPx, heightPx, 1.0);
    if (!surface)
        return nullptr;
    auto* cairo = cairo_create(surface);
    roundedRectangle(cairo, 0.5, 0.5, widthPx - 1.0, heightPx - 1.0, 12.0);
    cairo_set_source_rgba(cairo, 18.0 / 255.0, 22.0 / 255.0, 32.0 / 255.0, 0.82);
    cairo_fill_preserve(cairo);
    cairo_set_source_rgba(cairo, 1.0, 1.0, 1.0, 0.12);
    cairo_set_line_width(cairo, 1.0);
    cairo_stroke(cairo);

    cairo_save(cairo);
    roundedRectangle(cairo, 1.0, 1.0, widthPx - 2.0, heightPx - 2.0, 11.0);
    cairo_clip(cairo);
    const double maxWidth = std::max(1.0, widthPx - 32.0);
    fitFont(cairo, title, 18.0, maxWidth, true);
    cairo_set_source_rgba(cairo, 0.96, 0.97, 1.0, 0.94);
    centeredText(cairo, title, widthPx * 0.5, heightPx * 0.5 - 10.0);
    fitFont(cairo, appID, 12.0, maxWidth, false);
    cairo_set_source_rgba(cairo, 0.80, 0.84, 0.94, 0.66);
    centeredText(cairo, appID, widthPx * 0.5, heightPx * 0.5 + 17.0);
    cairo_restore(cairo);
    cairo_destroy(cairo);
    auto texture = upload(surface);
    cairo_surface_destroy(surface);
    return texture;
}

SP<Render::ITexture> makeEmptyStateTexture(bool hiddenTab, bool spanish, double scale) {
    const std::string text = hiddenTab ? (spanish ? "No hay ventanas ocultas" : "No hidden windows")
                                       : (spanish ? "No hay ventanas abiertas" : "No open windows");
    const auto extents = measureText(text, 16.0);
    const double width = std::ceil(extents.width + 8.0);
    constexpr double height = 40.0;
    auto* surface = surfaceFor(width, height, scale);
    if (!surface)
        return nullptr;
    auto* cairo = cairo_create(surface);
    cairo_scale(cairo, scale > 0.0 ? scale : 1.0, scale > 0.0 ? scale : 1.0);
    selectFont(cairo, 16.0);
    cairo_set_source_rgba(cairo, 0.90, 0.92, 0.98, 0.64);
    centeredText(cairo, text, width * 0.5, height * 0.5);
    cairo_destroy(cairo);
    auto texture = upload(surface);
    cairo_surface_destroy(surface);
    return texture;
}
