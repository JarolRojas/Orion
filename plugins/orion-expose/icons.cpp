#include "icons.hpp"

#include <hyprland/src/render/Renderer.hpp>

#include <cairo/cairo.h>
#include <gdk-pixbuf/gdk-pixbuf.h>
#include <gio/gdesktopappinfo.h>
#include <gio/gio.h>
#include <librsvg/rsvg.h>

#include <algorithm>
#include <cctype>
#include <charconv>
#include <cstdint>
#include <cstring>
#include <filesystem>
#include <memory>
#include <string>
#include <system_error>
#include <vector>

namespace {
namespace fs = std::filesystem;

template <typename T> using GPtr = std::unique_ptr<T, void (*)(gpointer)>;

std::string lower(std::string value) {
    std::transform(value.begin(), value.end(), value.begin(), [](unsigned char c) { return static_cast<char>(std::tolower(c)); });
    return value;
}

std::string stripImageExt(const std::string& value) {
    const std::string lowered = lower(value);
    for (const auto* extension : {".svg", ".png", ".xpm"}) {
        const std::string suffix = extension;
        if (lowered.ends_with(suffix))
            return value.substr(0, value.size() - suffix.size());
    }
    return value;
}

int iconResolution(const fs::path& path) {
    for (auto current = path.parent_path(); !current.empty() && current != current.root_path();
         current = current.parent_path()) {
        const std::string dir = lower(current.filename().string());
        const std::size_t separator = dir.find('x');
        if (separator == std::string::npos || separator == 0)
            continue;
        const std::string width = dir.substr(0, separator);
        int resolution = 0;
        const auto [end, error] = std::from_chars(width.data(), width.data() + width.size(), resolution);
        if (error != std::errc{} || end != width.data() + width.size() || resolution <= 0)
            continue;
        if (dir.find("@2", separator) != std::string::npos)
            resolution *= 2;
        return resolution;
    }
    return 0;
}

GPtr<GDesktopAppInfo> desktopInfo(const std::string& appID, const std::string& initialAppID) {
    std::vector<std::string> names;
    for (const auto* id : {&appID, &initialAppID}) {
        if (id->empty())
            continue;
        for (const auto& base : {*id, lower(*id)}) {
            names.push_back(base);
            if (!base.ends_with(".desktop"))
                names.push_back(base + ".desktop");
        }
    }
    for (const auto& name : names) {
        auto* info = g_desktop_app_info_new(name.c_str());
        if (info)
            return {info, g_object_unref};
    }

    const fs::path home = g_get_home_dir();
    const std::vector<fs::path> dirs = {"/usr/share/applications", home / ".local/share/applications"};
    for (const auto& dir : dirs) {
        std::error_code ec;
        fs::directory_iterator it(dir, fs::directory_options::skip_permission_denied, ec);
        const fs::directory_iterator end;
        while (!ec && it != end) {
            const auto& entry = *it;
            if (entry.path().extension() == ".desktop") {
                GPtr<GDesktopAppInfo> info{g_desktop_app_info_new_from_filename(entry.path().c_str()), g_object_unref};
                if (info) {
                    const std::string stem = lower(entry.path().stem().string());
                    const auto* wmClass = g_desktop_app_info_get_startup_wm_class(info.get());
                    const std::string wm = wmClass ? lower(wmClass) : "";
                    for (const auto* id : {&appID, &initialAppID}) {
                        if (!id->empty() && (stem == lower(*id) || (!wm.empty() && wm == lower(*id))))
                            return info;
                    }
                }
            }
            it.increment(ec);
        }
    }
    return {nullptr, g_object_unref};
}

std::string iconName(const std::string& appID, const std::string& initialAppID) {
    auto info = desktopInfo(appID, initialAppID);
    if (info) {
        auto* icon = g_app_info_get_icon(G_APP_INFO(info.get()));
        if (icon) {
            auto* name = g_icon_to_string(icon);
            if (name) {
                std::string result = name;
                g_free(name);
                return result;
            }
        }
    }
    return lower(!appID.empty() ? appID : initialAppID);
}

fs::path findInDirectory(const fs::path& dir, const std::string& name) {
    std::error_code ec;
    fs::recursive_directory_iterator it(dir, fs::directory_options::skip_permission_denied, ec);
    const fs::recursive_directory_iterator end;
    fs::path png;
    int pngResolution = -1;
    while (!ec && it != end) {
        const auto extension = lower(it->path().extension().string());
        if ((extension == ".svg" || extension == ".png") && lower(it->path().stem().string()) == lower(name)) {
            if (extension == ".svg")
                return it->path();
            const int resolution = iconResolution(it->path());
            if (resolution > pngResolution) {
                png = it->path();
                pngResolution = resolution;
            }
        }
        it.increment(ec);
    }
    return png;
}

fs::path findIcon(const std::string& name) {
    if (name.empty())
        return {};
    const fs::path direct = name;
    std::error_code ec;
    if (direct.is_absolute() && fs::is_regular_file(direct, ec))
        return direct;

    const std::string targetName = stripImageExt(direct.filename().string());
    const fs::path home = g_get_home_dir();
    const std::vector<fs::path> dirs = {home / ".local/share/icons", "/usr/share/icons/Papirus-Dark", "/usr/share/icons/Papirus",
                                        "/usr/share/icons/Adwaita",       "/usr/share/icons/breeze",       "/usr/share/icons/hicolor",
                                        "/usr/share/pixmaps"};
    for (const auto& dir : dirs) {
        auto path = findInDirectory(dir, targetName);
        if (!path.empty())
            return path;
    }
    return {};
}

cairo_surface_t* newSurface(int pxSize) {
    auto* surface = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, pxSize, pxSize);
    if (cairo_surface_status(surface) != CAIRO_STATUS_SUCCESS) {
        cairo_surface_destroy(surface);
        return nullptr;
    }
    return surface;
}

bool renderSvg(const fs::path& path, cairo_t* cairo, int pxSize) {
    GError* error = nullptr;
    GPtr<RsvgHandle> handle{rsvg_handle_new_from_file(path.c_str(), &error), g_object_unref};
    if (error)
        g_error_free(error);
    if (!handle)
        return false;
    const RsvgRectangle viewport = {0.0, 0.0, static_cast<double>(pxSize), static_cast<double>(pxSize)};
    const bool rendered = rsvg_handle_render_document(handle.get(), cairo, &viewport, &error);
    if (error)
        g_error_free(error);
    return rendered;
}

bool renderPng(const fs::path& path, cairo_surface_t* surface, int pxSize) {
    GError* error = nullptr;
    GPtr<GdkPixbuf> pixbuf{gdk_pixbuf_new_from_file_at_scale(path.c_str(), pxSize, pxSize, TRUE, &error), g_object_unref};
    if (error)
        g_error_free(error);
    if (!pixbuf)
        return false;

    cairo_surface_flush(surface);
    auto* destination = cairo_image_surface_get_data(surface);
    const int destinationStride = cairo_image_surface_get_stride(surface);
    const auto* source = gdk_pixbuf_read_pixels(pixbuf.get());
    const int sourceStride = gdk_pixbuf_get_rowstride(pixbuf.get());
    const int channels = gdk_pixbuf_get_n_channels(pixbuf.get());
    const int width = gdk_pixbuf_get_width(pixbuf.get());
    const int height = gdk_pixbuf_get_height(pixbuf.get());
    const int offsetX = (pxSize - width) / 2;
    const int offsetY = (pxSize - height) / 2;
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            const auto* pixel = source + y * sourceStride + x * channels;
            const uint32_t alpha = channels == 4 ? pixel[3] : 255;
            const uint32_t red = pixel[0] * alpha / 255;
            const uint32_t green = pixel[1] * alpha / 255;
            const uint32_t blue = pixel[2] * alpha / 255;
            const uint32_t value = (alpha << 24) | (red << 16) | (green << 8) | blue;
            std::memcpy(destination + (y + offsetY) * destinationStride + (x + offsetX) * 4, &value, sizeof(value));
        }
    }
    cairo_surface_mark_dirty(surface);
    return true;
}

void renderFallback(cairo_t* cairo, const std::string& appID, const std::string& initialAppID, int pxSize) {
    const std::string& id = !appID.empty() ? appID : initialAppID;
    unsigned char letter = id.empty() ? '?' : static_cast<unsigned char>(id.front());
    if (!std::isalnum(letter))
        letter = '?';
    const char glyph[2] = {static_cast<char>(std::toupper(letter)), '\0'};
    cairo_select_font_face(cairo, "Inter", CAIRO_FONT_SLANT_NORMAL, CAIRO_FONT_WEIGHT_BOLD);
    cairo_set_font_size(cairo, pxSize * 0.58);
    cairo_set_source_rgba(cairo, 0.90, 0.93, 1.0, 0.58);
    cairo_text_extents_t extents;
    cairo_text_extents(cairo, glyph, &extents);
    cairo_move_to(cairo, (pxSize - extents.width) * 0.5 - extents.x_bearing, (pxSize - extents.height) * 0.5 - extents.y_bearing);
    cairo_show_text(cairo, glyph);
}
}

SP<Render::ITexture> CExposeIconCache::get(const std::string& appID, const std::string& initialAppID, int pxSize) {
    if (pxSize <= 0 || !g_pHyprRenderer)
        return nullptr;
    const std::string key = appID + '\x1f' + initialAppID + '\x1f' + std::to_string(pxSize);
    if (const auto it = m_cache.find(key); it != m_cache.end())
        return it->second;

    auto* surface = newSurface(pxSize);
    if (!surface)
        return nullptr;
    auto* cairo = cairo_create(surface);
    const auto path = findIcon(iconName(appID, initialAppID));
    bool rendered = false;
    if (!path.empty()) {
        if (lower(path.extension().string()) == ".svg")
            rendered = renderSvg(path, cairo, pxSize);
        else
            rendered = renderPng(path, surface, pxSize);
    }
    if (!rendered)
        renderFallback(cairo, appID, initialAppID, pxSize);
    cairo_destroy(cairo);
    auto texture = g_pHyprRenderer->createTexture(surface);
    cairo_surface_destroy(surface);
    if (texture)
        m_cache.emplace(key, texture);
    return texture;
}

void CExposeIconCache::clear() {
    m_cache.clear();
}
