// SPDX-License-Identifier: MIT
#pragma once

#include <QColor>
#include <QImage>
#include <QRect>

// Picks a colour for text drawn over `area` of a picture: the picture's main hue,
// made light or dark enough to read there.
QColor textColorFor(const QImage &image, QRect area);

// WCAG relative luminance, from 0 (black) to 1 (white).
double luminance(const QColor &color);
