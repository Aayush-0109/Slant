// SPDX-License-Identifier: MIT
#pragma once

#include <QImage>
#include <QSize>
#include <QString>
#include <QStringList>

// Keeps screen-sized copies of wallpapers on disk, because decoding the originals is slow.
// Safe to use from several threads at once.
class ImageCache
{
public:
    enum class Fit {
        Cover, // shrunk to cover the target, keeping the whole picture
        Crop,  // shrunk to cover the target, then cut to exactly its size
    };

    explicit ImageCache(QString folder);

    QImage load(const QString &path, QSize target, Fit fit) const;
    void removeUnused(const QStringList &paths) const;

    static QImage render(const QString &path, QSize target, Fit fit);

private:
    static QString sourceKey(const QString &path);

    QString m_folder;
};
