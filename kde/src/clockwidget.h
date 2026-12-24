// SPDX-License-Identifier: MIT
#pragma once

#include "imagecache.h"

#include <QString>

// Recolours the "Modern Clock" desktop widget to suit a wallpaper.
// Blocks while it talks to Plasma, so call it from a worker thread.
void matchClockWidget(const ImageCache &cache, const QString &wallpaper);
