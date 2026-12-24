// SPDX-License-Identifier: MIT
#include "library.h"

#include "imageprovider.h"

#include <QDir>
#include <QFileInfo>

#include <algorithm>

namespace
{
constexpr QSize ThumbnailSize(960, 540);

QStringList scan(const QString &folder)
{
    static const QStringList patterns{
        QStringLiteral("*.avif"), QStringLiteral("*.bmp"), QStringLiteral("*.gif"), QStringLiteral("*.jpeg"),
        QStringLiteral("*.jpg"), QStringLiteral("*.jxl"), QStringLiteral("*.png"), QStringLiteral("*.webp"),
    };
    const QDir dir(folder);
    QStringList paths = dir.entryList(patterns, QDir::Files | QDir::Readable, QDir::NoSort);
    std::ranges::sort(paths, [](const QString &a, const QString &b) {
        return a.compare(b, Qt::CaseInsensitive) < 0;
    });
    for (QString &path : paths) {
        path = dir.absoluteFilePath(path);
    }
    return paths;
}
}

Library::Library(QString folder, QObject *parent)
    : QObject(parent)
    , m_folder(std::move(folder))
    , m_all(scan(m_folder))
    , m_paths(m_all)
{
}

QString Library::folder() const
{
    return m_folder;
}

QStringList Library::allPaths() const
{
    return m_all;
}

QStringList Library::paths() const
{
    return m_paths;
}

QString Library::filter() const
{
    return m_filter;
}

void Library::setFilter(const QString &filter)
{
    if (filter == m_filter) {
        return;
    }
    m_filter = filter;
    m_paths.clear();
    std::ranges::copy_if(m_all, std::back_inserter(m_paths), [this](const QString &path) {
        return QFileInfo(path).completeBaseName().contains(m_filter, Qt::CaseInsensitive);
    });
    Q_EMIT filterChanged();
    Q_EMIT pathsChanged();
}

QUrl Library::thumbnail(const QString &path) const
{
    return ImageProvider::url(path, ThumbnailSize, ImageCache::Fit::Cover);
}

QUrl Library::preview(const QString &path, QSize screen) const
{
    return ImageProvider::url(path, screen, ImageCache::Fit::Crop);
}
