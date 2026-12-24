// SPDX-License-Identifier: MIT
#pragma once

#include <QObject>
#include <QString>
#include <qqmlregistration.h>

// Reads and sets the Plasma wallpaper on every screen, and on the lock screen if asked to.
class Wallpaper : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_UNCREATABLE("Created in C++")
    Q_PROPERTY(QString current READ current CONSTANT)

public:
    explicit Wallpaper(bool syncLockScreen, QObject *parent = nullptr);

    QString current() const;
    Q_INVOKABLE void apply(const QString &path);

Q_SIGNALS:
    void applied(const QString &path);
    void failed(const QString &reason);

private:
    void finishOne(const QString &path, const QString &error);

    QString m_current;
    QString m_error;
    int m_pending = 0;
    bool m_syncLockScreen;
};
