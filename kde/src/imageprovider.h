// SPDX-License-Identifier: MIT
#pragma once

#include "imagecache.h"

#include <QQuickImageProvider>
#include <QUrl>

// Serves cached wallpapers to QML as image://wallpaper/... on Qt's image loading threads.
class ImageProvider : public QQuickImageProvider
{
public:
    explicit ImageProvider(const ImageCache &cache);

    QImage requestImage(const QString &id, QSize *size, const QSize &requestedSize) override;

    static QString name();
    static QUrl url(const QString &path, QSize target, ImageCache::Fit fit);

private:
    ImageCache m_cache;
};
