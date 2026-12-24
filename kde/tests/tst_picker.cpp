// SPDX-License-Identifier: MIT
#include "imageprovider.h"
#include "library.h"

#include <QDir>
#include <QImage>
#include <QQmlContext>
#include <QQmlEngine>
#include <QTemporaryDir>
#include <QtQml/qqmlextensionplugin.h>
#include <QtQuickTest>

Q_IMPORT_QML_PLUGIN(SlantPlugin)

class Setup : public QObject
{
    Q_OBJECT

    QTemporaryDir m_dir;

public Q_SLOTS:
    void qmlEngineAvailable(QQmlEngine *engine)
    {
        const QStringList names{QStringLiteral("city"), QStringLiteral("forest"), QStringLiteral("lake"),
                                QStringLiteral("mountain"), QStringLiteral("train")};
        const QList<QColor> colors{Qt::gray, Qt::red, Qt::green, Qt::blue, Qt::white};
        QImage image(64, 36, QImage::Format_RGB32);
        QDir(m_dir.path()).mkdir(QStringLiteral("wallpapers"));
        for (qsizetype i = 0; i < names.size(); ++i) {
            image.fill(colors[i]);
            image.save(m_dir.filePath(QStringLiteral("wallpapers/%1.png").arg(names[i])));
        }
        engine->addImageProvider(ImageProvider::name(),
                                 new ImageProvider(ImageCache(m_dir.filePath(QStringLiteral("cache")))));
        auto *library = new Library(m_dir.filePath(QStringLiteral("wallpapers")), engine);
        engine->rootContext()->setContextProperty(QStringLiteral("testLibrary"), library);
    }
};

QUICK_TEST_MAIN_WITH_SETUP(picker, Setup)
#include "tst_picker.moc"
