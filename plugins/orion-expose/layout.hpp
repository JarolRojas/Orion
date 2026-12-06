#pragma once

#include <hyprland/src/helpers/math/Math.hpp>

#include <vector>

std::vector<CBox> computeLayout(const std::vector<Vector2D>& sizes, double monW, double monH);
int nextSlotIndex(const std::vector<CBox>& slots, int current, int dx, int dy);
CBox closeButtonBox(const CBox& tileBox);
CBox appIconBox(const CBox& tileBox);
