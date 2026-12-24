// SPDX-License-Identifier: MIT
#include "wallpaper.h"

#include <KConfig>
#include <KConfigGroup>

#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QDBusReply>
#include <QGuiApplication>
#include <QUrl>
#include <QVariantMap>

namespace
{
constexpr int ReadTimeoutMs = 500;

QString plugin()
{
    return QStringLiteral("org.kde.image");
}

QDBusMessage plasmaCall(const QString &method)
{
    return QDBusMessage::createMethodCall(QStringLiteral("org.kde.plasmashell"),
                                          QStringLiteral("/PlasmaShell"),
                                          QStringLiteral("org.kde.PlasmaShell"),
                                          method);
}

QString readCurrent()
{
    QDBusMessage message = plasmaCall(QStringLiteral("wallpaper"));
    message << 0U;
    const QDBusReply<QVariantMap> reply = QDBusConnection::sessionBus().call(message, QDBus::Block, ReadTimeoutMs);
    const QString image = reply.value().value(QStringLiteral("Image")).toString();
    const QUrl url(image);
    return url.isLocalFile() ? url.toLocalFile() : image;
}

void setLockScreen(const QString &image)
{
    // Written to disk when it goes out of scope.
    KConfig config(QStringLiteral("kscreenlockerrc"), KConfig::NoGlobals);
    KConfigGroup greeter = config.group(QStringLiteral("Greeter"));
    greeter.writeEntry("WallpaperPlugin", plugin());
    KConfigGroup general = greeter.group(QStringLiteral("Wallpaper")).group(plugin()).group(QStringLiteral("General"));
    general.writeEntry("Image", image);
    general.writeEntry("PreviewImage", image);
}
}

Wallpaper::Wallpaper(bool syncLockScreen, QObject *parent)
    : QObject(parent)
    , m_current(readCurrent())
    , m_syncLockScreen(syncLockScreen)
{
}

QString Wallpaper::current() const
{
    return m_current;
}

void Wallpaper::apply(const QString &path)
{
    if (m_pending > 0) {
        return;
    }
    m_error.clear();
    const QVariantMap parameters{{QStringLiteral("Image"), QUrl::fromLocalFile(path).toString()}};
    m_pending = static_cast<int>(QGuiApplication::screens().size());
    for (uint screen = 0, count = static_cast<uint>(m_pending); screen < count; ++screen) {
        QDBusMessage message = plasmaCall(QStringLiteral("setWallpaper"));
        message << plugin() << parameters << screen;
        auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(message), this);
        connect(watcher, &QDBusPendingCallWatcher::finished, this, [this, path, watcher] {
            const QDBusPendingReply<> reply = *watcher;
            watcher->deleteLater();
            finishOne(path, reply.isError() ? reply.error().message() : QString());
        });
    }
}

void Wallpaper::finishOne(const QString &path, const QString &error)
{
    if (!error.isEmpty()) {
        m_error = error;
    }
    if (--m_pending > 0) {
        return;
    }
    if (!m_error.isEmpty()) {
        Q_EMIT failed(m_error);
        return;
    }
    if (m_syncLockScreen) {
        setLockScreen(QUrl::fromLocalFile(path).toString());
    }
    Q_EMIT applied(path);
}
