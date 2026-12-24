// SPDX-License-Identifier: MIT
#include "textcolor.h"

#include <algorithm>
#include <array>
#include <cmath>
#include <vector>

namespace
{
constexpr double WantedContrast = 4.5;
constexpr int HueBins = 24;

struct Tint {
    double hue = 0;
    double saturation = 0;
};

double contrast(double a, double b)
{
    return (std::max(a, b) + 0.05) / (std::min(a, b) + 0.05);
}

Tint mainTint(const QImage &image)
{
    struct Bin {
        double weight = 0;
        double hue = 0;
        double saturation = 0;
    };
    std::array<Bin, HueBins> bins;
    const QImage small = image.scaled(64, 36, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    for (int y = 0; y < small.height(); ++y) {
        for (int x = 0; x < small.width(); ++x) {
            const QColor color = small.pixelColor(x, y).toHsv();
            if (color.hsvHueF() < 0) {
                continue;
            }
            const double weight = color.hsvSaturationF() * color.valueF();
            Bin &bin = bins[std::min(HueBins - 1, static_cast<int>(color.hsvHueF() * HueBins))];
            bin.weight += weight;
            bin.hue += weight * color.hsvHueF();
            bin.saturation += weight * color.hsvSaturationF();
        }
    }
    const Bin &top = *std::ranges::max_element(bins, {}, &Bin::weight);
    if (top.weight <= 0) {
        return {};
    }
    return {top.hue / top.weight, top.saturation / top.weight};
}

std::vector<double> sortedLuminance(const QImage &image)
{
    const QImage small = image.scaled(48, 16, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    std::vector<double> values;
    for (int y = 0; y < small.height(); ++y) {
        for (int x = 0; x < small.width(); ++x) {
            values.push_back(luminance(small.pixelColor(x, y)));
        }
    }
    std::ranges::sort(values);
    return values;
}
}

double luminance(const QColor &color)
{
    const auto linear = [](double value) {
        return value <= 0.04045 ? value / 12.92 : std::pow((value + 0.055) / 1.055, 2.4);
    };
    return 0.2126 * linear(color.redF()) + 0.7152 * linear(color.greenF()) + 0.0722 * linear(color.blueF());
}

QColor textColorFor(const QImage &image, QRect area)
{
    if (image.isNull()) {
        return {};
    }
    const QRect visible = area.intersected(image.rect());
    const std::vector<double> behind = sortedLuminance(visible.isEmpty() ? image : image.copy(visible));

    // Judged against the harder part of the background, not its average.
    const double darker = behind[behind.size() * 3 / 10];
    const double lighter = behind[behind.size() * 7 / 10];
    const bool useLight = contrast(1, lighter) >= contrast(0, darker);
    const double background = useLight ? lighter : darker;

    const Tint tint = mainTint(image);
    const double saturation = std::min(tint.saturation, useLight ? 0.6 : 0.5);
    const double end = useLight ? 0.94 : 0.08;
    QColor color;
    for (int step = 0; step <= 20; ++step) {
        color = QColor::fromHslF(static_cast<float>(tint.hue),
                                 static_cast<float>(saturation),
                                 static_cast<float>(0.5 + (end - 0.5) * step / 20)).toRgb();
        if (contrast(luminance(color), background) >= WantedContrast) {
            break;
        }
    }
    return color;
}
