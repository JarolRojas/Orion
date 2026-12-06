#pragma once

#include <hyprland/src/helpers/memory/Memory.hpp>
#include <hyprland/src/render/Texture.hpp>

#include <string>
#include <unordered_map>

class CExposeIconCache {
  public:
    SP<Render::ITexture> get(const std::string& appID, const std::string& initialAppID, int pxSize);
    void clear();

  private:
    std::unordered_map<std::string, SP<Render::ITexture>> m_cache;
};
