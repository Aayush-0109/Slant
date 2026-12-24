// SPDX-License-Identifier: MIT
#pragma once

#include <QObject>

// Lets a second launch close the picker that is already open, so the shortcut toggles it.
class Instance : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "io.github.aayush_0109.Slant")

public:
    using QObject::QObject;

public Q_SLOTS:
    Q_SCRIPTABLE void close()
    {
        Q_EMIT closeRequested();
    }

Q_SIGNALS:
    void closeRequested();
};
