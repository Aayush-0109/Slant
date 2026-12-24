// SPDX-License-Identifier: MIT
#include "imagecache.h"
#include "imageprovider.h"
#include "library.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QImage>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTest>

using namespace Qt::StringLiterals;

class CoreTest : public QObject
{
    Q_OBJECT

    QTemporaryDir m_dir;

    QString makeImage(const QString &name, QSize size, const QColor &color = Qt::red)
    {
        const QString path = m_dir.filePath(name);
        QDir().mkpath(QFileInfo(path).path());
        QImage image(size, QImage::Format_RGB32);
        image.fill(color);
        return image.save(path) ? path : QString();
    }

    static QStringList names(const QStringList &paths)
    {
        QStringList result;
        for (const QString &path : paths) {
            result << QFileInfo(path).fileName();
        }
        return result;
    }

private Q_SLOTS:
    void listsOnlyImagesInNameOrder()
    {
        makeImage(u"list/beta.png"_s, {8, 8});
        makeImage(u"list/Alpha.JPG"_s, {8, 8});
        QFile notes(m_dir.filePath(u"list/notes.txt"_s));
        QVERIFY(notes.open(QIODevice::WriteOnly));
        QDir().mkpath(m_dir.filePath(u"list/folder.png"_s));

        QCOMPARE(names(Library(m_dir.filePath(u"list"_s)).paths()), QStringList({u"Alpha.JPG"_s, u"beta.png"_s}));
    }

    void missingFolderIsEmpty()
    {
        QVERIFY(Library(m_dir.filePath(u"nowhere"_s)).paths().isEmpty());
    }

    void filterIgnoresCaseAndExtension()
    {
        makeImage(u"filter/Forest night.png"_s, {8, 8});
        makeImage(u"filter/train.png"_s, {8, 8});
        Library library(m_dir.filePath(u"filter"_s));
        QSignalSpy changed(&library, &Library::pathsChanged);

        library.setFilter(u"FOREST"_s);
        QCOMPARE(names(library.paths()), QStringList{u"Forest night.png"_s});
        library.setFilter(u"png"_s);
        QVERIFY(library.paths().isEmpty());
        library.setFilter({});
        QCOMPARE(library.paths().size(), 2);
        QCOMPARE(changed.size(), 3);
    }

    void rendersToTheRequestedSize()
    {
        const QString wide = makeImage(u"render/wide.png"_s, {400, 100});
        QCOMPARE(ImageCache::render(wide, {100, 50}, ImageCache::Fit::Cover).size(), QSize(200, 50));
        QCOMPARE(ImageCache::render(wide, {100, 50}, ImageCache::Fit::Crop).size(), QSize(100, 50));

        const QString small = makeImage(u"render/small.png"_s, {40, 40});
        QCOMPARE(ImageCache::render(small, {100, 50}, ImageCache::Fit::Cover).size(), QSize(40, 40));
        QCOMPARE(ImageCache::render(small, {100, 50}, ImageCache::Fit::Crop).size(), QSize(100, 50));
    }

    void brokenImageIsNullAndNotCached()
    {
        QFile broken(m_dir.filePath(u"broken.png"_s));
        QVERIFY(broken.open(QIODevice::WriteOnly));
        broken.write("not an image");
        broken.close();
        const QString folder = m_dir.filePath(u"cache-broken"_s);

        QVERIFY(ImageCache(folder).load(broken.fileName(), {50, 50}, ImageCache::Fit::Crop).isNull());
        QVERIFY(QDir(folder).isEmpty());
    }

    void editedWallpaperIsRenderedAgain()
    {
        const QString folder = m_dir.filePath(u"cache-edit"_s);
        const ImageCache cache(folder);
        const QString path = makeImage(u"edit.png"_s, {64, 64}, Qt::red);
        QVERIFY(cache.load(path, {32, 32}, ImageCache::Fit::Crop).pixelColor(5, 5).red() > 200);
        QCOMPARE(QDir(folder).entryList(QDir::Files).size(), 1);

        makeImage(u"edit.png"_s, {80, 80}, Qt::blue);
        QVERIFY(cache.load(path, {32, 32}, ImageCache::Fit::Crop).pixelColor(5, 5).blue() > 200);

        cache.removeUnused({path});
        QCOMPARE(QDir(folder).entryList(QDir::Files).size(), 1);
        cache.removeUnused({});
        QVERIFY(QDir(folder).isEmpty());
    }

    void providerHandlesAwkwardNames()
    {
        const QString path = makeImage(u"odd/50% off #1 é?.png"_s, {64, 36});
        QVERIFY(!path.isEmpty());
        const QUrl url = ImageProvider::url(path, {32, 18}, ImageCache::Fit::Crop);
        const QString id = url.toString(QUrl::RemoveScheme | QUrl::RemoveAuthority).mid(1);
        ImageProvider provider{ImageCache(m_dir.filePath(u"cache-odd"_s))};
        QSize size;
        QCOMPARE(provider.requestImage(id, &size, {}).size(), QSize(32, 18));
        QCOMPARE(size, QSize(32, 18));
    }
};

QTEST_GUILESS_MAIN(CoreTest)
#include "tst_core.moc"
