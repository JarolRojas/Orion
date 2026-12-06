#include "layout.hpp"

#include <algorithm>
#include <cmath>
#include <limits>
#include <numeric>

namespace {
constexpr double MARGIN_X = 56.0;
constexpr double MARGIN_TOP = 76.0;
constexpr double MARGIN_BOTTOM = 54.0;
constexpr double GAP = 24.0;
constexpr double MAX_SCALE = 0.85;

struct SRow {
    int begin = 0;
    int end = 0;
    double width = 0.0;
    double height = 0.0;
};

bool fits(const std::vector<Vector2D>& sizes, int rowCount, double scale, double usableW, double usableH,
          std::vector<SRow>* result = nullptr) {
    const int count = static_cast<int>(sizes.size());
    const double infinity = std::numeric_limits<double>::infinity();
    std::vector<std::vector<double>> cost(rowCount + 1, std::vector<double>(count + 1, infinity));
    std::vector<std::vector<int>> previous(rowCount + 1, std::vector<int>(count + 1, -1));
    cost[0][0] = 0.0;

    for (int row = 1; row <= rowCount; ++row) {
        for (int end = row; end <= count; ++end) {
            double width = 0.0;
            double height = 0.0;
            for (int begin = end - 1; begin >= row - 1; --begin) {
                width += std::max(1.0, sizes[begin].x);
                height = std::max(height, std::max(1.0, sizes[begin].y));
                const double rowWidth = width * scale + GAP * (end - begin - 1);
                if (rowWidth > usableW || !std::isfinite(cost[row - 1][begin]))
                    continue;
                const double totalHeight = cost[row - 1][begin] + height * scale + (row > 1 ? GAP : 0.0);
                if (totalHeight <= usableH && totalHeight < cost[row][end]) {
                    cost[row][end] = totalHeight;
                    previous[row][end] = begin;
                }
            }
        }
    }

    if (!std::isfinite(cost[rowCount][count]))
        return false;
    if (!result)
        return true;

    std::vector<SRow> rows(rowCount);
    int end = count;
    for (int row = rowCount; row > 0; --row) {
        const int begin = previous[row][end];
        rows[row - 1] = {begin, end, 0.0, 0.0};
        for (int i = begin; i < end; ++i) {
            rows[row - 1].width += std::max(1.0, sizes[i].x);
            rows[row - 1].height = std::max(rows[row - 1].height, std::max(1.0, sizes[i].y));
        }
        end = begin;
    }
    *result = std::move(rows);
    return true;
}
}

std::vector<CBox> computeLayout(const std::vector<Vector2D>& sizes, double monW, double monH) {
    std::vector<CBox> result(sizes.size());
    if (sizes.empty())
        return result;

    const double usableW = std::max(1.0, monW - 2.0 * MARGIN_X);
    const double usableH = std::max(1.0, monH - MARGIN_TOP - MARGIN_BOTTOM);
    double bestScale = 0.0;
    std::vector<SRow> bestRows;

    for (int rowCount = 1; rowCount <= std::min<int>(4, sizes.size()); ++rowCount) {
        if (!fits(sizes, rowCount, MAX_SCALE, usableW, usableH)) {
            double low = 0.0;
            double high = MAX_SCALE;
            for (int i = 0; i < 48; ++i) {
                const double middle = (low + high) * 0.5;
                if (fits(sizes, rowCount, middle, usableW, usableH))
                    low = middle;
                else
                    high = middle;
            }
            if (low <= bestScale)
                continue;
            bestScale = low;
        } else {
            bestScale = MAX_SCALE;
        }
        std::vector<SRow> rows;
        fits(sizes, rowCount, bestScale, usableW, usableH, &rows);
        bestRows = std::move(rows);
        if (bestScale == MAX_SCALE)
            break;
    }

    double totalHeight = GAP * (static_cast<double>(bestRows.size()) - 1.0);
    for (const auto& row : bestRows)
        totalHeight += row.height * bestScale;
    double y = MARGIN_TOP + (usableH - totalHeight) * 0.5;
    for (const auto& row : bestRows) {
        const double rowWidth = row.width * bestScale + GAP * (row.end - row.begin - 1);
        double x = MARGIN_X + (usableW - rowWidth) * 0.5;
        const double rowHeight = row.height * bestScale;
        for (int i = row.begin; i < row.end; ++i) {
            const double width = std::max(1.0, sizes[i].x) * bestScale;
            const double height = std::max(1.0, sizes[i].y) * bestScale;
            result[i] = {x, y + (rowHeight - height) * 0.5, width, height};
            x += width + GAP;
        }
        y += rowHeight + GAP;
    }
    return result;
}

int nextSlotIndex(const std::vector<CBox>& slots, int current, int dx, int dy) {
    if (slots.empty() || current < 0 || current >= static_cast<int>(slots.size()) || (dx == 0 && dy == 0))
        return current;
    const Vector2D origin{slots[current].x + slots[current].width * 0.5, slots[current].y + slots[current].height * 0.5};
    double bestScore = std::numeric_limits<double>::infinity();
    int best = current;
    for (int i = 0; i < static_cast<int>(slots.size()); ++i) {
        if (i == current)
            continue;
        const Vector2D center{slots[i].x + slots[i].width * 0.5, slots[i].y + slots[i].height * 0.5};
        const double along = (center.x - origin.x) * dx + (center.y - origin.y) * dy;
        if (along <= 1.0)
            continue;
        const double across = std::abs((center.x - origin.x) * dy - (center.y - origin.y) * dx);
        const double score = along + across * 2.5;
        if (score < bestScore) {
            bestScore = score;
            best = i;
        }
    }
    return best;
}

CBox closeButtonBox(const CBox& tileBox) {
    return {tileBox.x + tileBox.width - 14.0, tileBox.y - 14.0, 28.0, 28.0};
}

CBox appIconBox(const CBox& tileBox) {
    return {tileBox.x + tileBox.width * 0.5 - 22.0, tileBox.y + tileBox.height - 22.0, 44.0, 44.0};
}
