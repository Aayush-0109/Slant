// SPDX-License-Identifier: MIT
#include "clockwidget.h"

#include "textcolor.h"

#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusReply>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLoggingCategory>

namespace
{
constexpr int TimeoutMs = 2000;

QString runInPlasma(const QString &script)
{
    QDBusMessage message = QDBusMessage::createMethodCall(QStringLiteral("org.kde.plasmashell"),
                                                          QStringLiteral("/PlasmaShell"),
                                                          QStringLiteral("org.kde.PlasmaShell"),
                                                          QStringLiteral("evaluateScript"));
    message << script;
    const QDBusReply<QString> reply = QDBusConnection::sessionBus().call(message, QDBus::Block, TimeoutMs);
    if (!reply.isValid()) {
        qWarning("Could not reach the clock widget: %s", qPrintable(reply.error().message()));
    }
    return reply.value();
}

QString findClocks()
{
    return QStringLiteral(R"(
        const found = [];
        desktops().forEach(desktop => {
            const screen = screenGeometry(desktop.screen);
            desktop.widgets("com.github.prayag2.modernclock").forEach(clock => {
                const area = clock.geometry;
                found.push({id: clock.id, screenWidth: screen.width, screenHeight: screen.height,
                            x: area.x, y: area.y, width: area.width, height: area.height});
            });
        });
        print(JSON.stringify(found));
    )");
}

QString paintClock(int id, const QColor &color)
{
    return QStringLiteral(R"(
        desktops().forEach(desktop => {
            const clock = desktop.widgetById(%1);
            if (clock) {
                clock.currentConfigGroup = ["Appearance"];
                ["day_font_color", "date_font_color", "time_font_color"].forEach(
                    key => clock.writeConfig(key, "%2,%3,%4"));
                clock.reloadConfig();
            }
        });
    )").arg(id).arg(color.red()).arg(color.green()).arg(color.blue());
}
}

void matchClockWidget(const ImageCache &cache, const QString &wallpaper)
{
    const QJsonArray clocks = QJsonDocument::fromJson(runInPlasma(findClocks()).toUtf8()).array();
    for (const QJsonValue &value : clocks) {
        const QJsonObject clock = value.toObject();
        const QSize screen(clock[QLatin1String("screenWidth")].toInt(), clock[QLatin1String("screenHeight")].toInt());
        const QRect area(clock[QLatin1String("x")].toInt(), clock[QLatin1String("y")].toInt(),
                         clock[QLatin1String("width")].toInt(), clock[QLatin1String("height")].toInt());
        if (screen.isEmpty()) {
            continue;
        }
        const QColor color = textColorFor(cache.load(wallpaper, screen, ImageCache::Fit::Crop), area);
        if (color.isValid()) {
            runInPlasma(paintClock(clock[QLatin1String("id")].toInt(), color));
        }
    }
}
