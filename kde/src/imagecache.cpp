// SPDX-License-Identifier: MIT
#include "imagecache.h"

#include <QCryptographicHash>
#include <QDateTime>
#include <QDir>
#include <QFileInfo>
#include <QImageReader>
#include <QSaveFile>
#include <QSet>

#include <algorithm>

namespace
{
constexpr int JpegQuality = 92;

QSize shrinkToCover(QSize image, QSize target)
{
    const QSize covering = image.scaled(target, Qt::KeepAspectRatioByExpanding);
    return covering.width() < image.width() ? covering : image;
}
}

ImageCache::ImageCache(QString folder)
    : m_folder(std::move(folder))
{
    QDir().mkpath(m_folder);
}

QString ImageCache::sourceKey(const QString &path)
{
    const QFileInfo info(path);
    QCryptographicHash hash(QCryptographicHash::Sha1);
    hash.addData(info.absoluteFilePath().toUtf8());
    hash.addData(QByteArray::number(info.lastModified().toMSecsSinceEpoch()));
    hash.addData(QByteArray::number(info.size()));
    return QString::fromLatin1(hash.result().toHex());
}

QImage ImageCache::render(const QString &path, QSize target, Fit fit)
{
    QImageReader reader(path);
    reader.setAutoTransform(true);
    reader.setDecideFormatFromContent(true);

    // The size and scaled size are in the file's own orientation, before auto-transform.
    const bool sideways = reader.transformation() & QImageIOHandler::TransformationRotate90;
    const QSize stored = reader.size();
    if (stored.isValid()) {
        reader.setScaledSize(shrinkToCover(stored, sideways ? target.transposed() : target));
    }

    QImage image = reader.read();
    if (image.isNull()) {
        return {};
    }
    const QSize covering = fit == Fit::Crop
        ? image.size().scaled(target, Qt::KeepAspectRatioByExpanding)
        : shrinkToCover(image.size(), target);
    if (covering != image.size()) {
        image = image.scaled(covering, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    }
    if (fit == Fit::Crop) {
        QRect area(QPoint(), target);
        area.moveCenter(image.rect().center());
        image = image.copy(area.intersected(image.rect()));
    }
    return image.convertToFormat(QImage::Format_RGB32);
}

QImage ImageCache::load(const QString &path, QSize target, Fit fit) const
{
    const QString name = QStringLiteral("%1-%2x%3-%4.jpg")
                             .arg(sourceKey(path))
                             .arg(target.width())
                             .arg(target.height())
                             .arg(fit == Fit::Crop ? QLatin1String("crop") : QLatin1String("cover"));
    const QString cached = QDir(m_folder).filePath(name);

    QImage image(cached);
    if (!image.isNull()) {
        return image;
    }
    image = render(path, target, fit);
    if (!image.isNull()) {
        // Written to a temporary file first, so another thread never reads half an image.
        QSaveFile file(cached);
        if (file.open(QIODevice::WriteOnly) && image.save(&file, "JPG", JpegQuality)) {
            file.commit();
        }
    }
    return image;
}

void ImageCache::removeUnused(const QStringList &paths) const
{
    QSet<QString> keys;
    for (const QString &path : paths) {
        keys.insert(sourceKey(path));
    }
    QDir folder(m_folder);
    const QStringList files = folder.entryList({QStringLiteral("*.jpg")}, QDir::Files);
    for (const QString &file : files) {
        if (!keys.contains(file.section(QLatin1Char('-'), 0, 0))) {
            folder.remove(file);
        }
    }
}
