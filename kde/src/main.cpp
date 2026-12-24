// SPDX-License-Identifier: MIT
#include "imageprovider.h"
#include "instance.h"
#include "library.h"
#include "wallpaper.h"

#include <KConfigGroup>
#include <KSharedConfig>

#include <QCommandLineParser>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QGuiApplication>
#include <QIcon>
#include <QQmlApplicationEngine>
#include <QStandardPaths>
#include <QThreadPool>
#include <QtQml/qqmlextensionplugin.h>

Q_IMPORT_QML_PLUGIN(SlantPlugin)

namespace
{
QString appId()
{
    return QStringLiteral("io.github.aayush_0109.Slant");
}

QString defaultFolder()
{
    return QStandardPaths::writableLocation(QStandardPaths::PicturesLocation) + QStringLiteral("/Wallpapers");
}
}

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("slant"));
    app.setApplicationDisplayName(QStringLiteral("Slant"));
    app.setApplicationVersion(QStringLiteral(SLANT_VERSION));
    app.setDesktopFileName(appId());

    QCommandLineParser parser;
    parser.setApplicationDescription(QStringLiteral("Browse and set wallpapers with a live preview."));
    parser.addHelpOption();
    parser.addVersionOption();
    const QCommandLineOption folderOption(QStringLiteral("folder"),
                                          QStringLiteral("Show wallpapers from <folder>."),
                                          QStringLiteral("folder"));
    parser.addOption(folderOption);
    parser.process(app);

    QDBusConnection bus = QDBusConnection::sessionBus();
    const QString objectPath = QStringLiteral("/Slant");
    Instance instance;
    bus.registerObject(objectPath, &instance, QDBusConnection::ExportScriptableSlots);
    if (!bus.registerService(appId())) {
        bus.call(QDBusMessage::createMethodCall(appId(), objectPath, appId(), QStringLiteral("close")));
        return 0;
    }

    const KConfigGroup settings = KSharedConfig::openConfig(QStringLiteral("slantrc"))->group(QStringLiteral("General"));
    Library library(parser.isSet(folderOption) ? parser.value(folderOption)
                                               : settings.readPathEntry("Folder", defaultFolder()));
    Wallpaper wallpaper(settings.readEntry("SyncLockScreen", false));

    const ImageCache cache(QStandardPaths::writableLocation(QStandardPaths::GenericCacheLocation)
                           + QStringLiteral("/slant"));

    QQmlApplicationEngine engine;
    engine.addImageProvider(ImageProvider::name(), new ImageProvider(cache));
    engine.setInitialProperties({
        {QStringLiteral("library"), QVariant::fromValue(&library)},
        {QStringLiteral("wallpaper"), QVariant::fromValue(&wallpaper)},
    });
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Slant", "Main");
    if (engine.rootObjects().isEmpty()) {
        return 1;
    }
    QObject *window = engine.rootObjects().constFirst();
    QObject::connect(&instance, &Instance::closeRequested, window, [window] { QMetaObject::invokeMethod(window, "dismiss"); });

    if (!parser.isSet(folderOption)) {
        QThreadPool::globalInstance()->start([cache, paths = library.allPaths()] { cache.removeUnused(paths); });
    }
    return app.exec();
}
