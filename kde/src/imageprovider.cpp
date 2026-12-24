// SPDX-License-Identifier: MIT
#include "imageprovider.h"

ImageProvider::ImageProvider(const ImageCache &cache)
    : QQuickImageProvider(QQuickImageProvider::Image, QQmlImageProviderBase::ForceAsynchronousImageLoading)
    , m_cache(cache)
{
}

QString ImageProvider::name()
{
    return QStringLiteral("wallpaper");
}

QUrl ImageProvider::url(const QString &path, QSize target, ImageCache::Fit fit)
{
    // Hex keeps characters such as '%' and '#' in file names from being read as part of the URL.
    return QUrl(QStringLiteral("image://%1/%2/%3/%4/%5")
                    .arg(name(), fit == ImageCache::Fit::Crop ? QLatin1String("crop") : QLatin1String("cover"))
                    .arg(target.width())
                    .arg(target.height())
                    .arg(QString::fromLatin1(path.toUtf8().toHex())));
}

QImage ImageProvider::requestImage(const QString &id, QSize *size, const QSize &)
{
    const QStringList parts = id.split(QLatin1Char('/'));
    if (parts.size() != 4) {
        return {};
    }
    const auto fit = parts[0] == QLatin1String("crop") ? ImageCache::Fit::Crop : ImageCache::Fit::Cover;
    const QString path = QString::fromUtf8(QByteArray::fromHex(parts[3].toLatin1()));
    const QImage image = m_cache.load(path, {parts[1].toInt(), parts[2].toInt()}, fit);
    if (size) {
        *size = image.size();
    }
    return image;
}
