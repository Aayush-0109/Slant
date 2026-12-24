// SPDX-License-Identifier: MIT
#pragma once

#include <QObject>
#include <QSize>
#include <QStringList>
#include <QUrl>
#include <qqmlregistration.h>

// The wallpapers in one folder, narrowed down by what the user types.
class Library : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_UNCREATABLE("Created in C++")
    Q_PROPERTY(QString folder READ folder CONSTANT)
    Q_PROPERTY(QStringList paths READ paths NOTIFY pathsChanged)
    Q_PROPERTY(QString filter READ filter WRITE setFilter NOTIFY filterChanged)

public:
    explicit Library(QString folder, QObject *parent = nullptr);

    QString folder() const;
    QStringList allPaths() const;
    QStringList paths() const;
    QString filter() const;
    void setFilter(const QString &filter);

    Q_INVOKABLE QUrl thumbnail(const QString &path) const;
    Q_INVOKABLE QUrl preview(const QString &path, QSize screen) const;

Q_SIGNALS:
    void pathsChanged();
    void filterChanged();

private:
    QString m_folder;
    QStringList m_all;
    QStringList m_paths;
    QString m_filter;
};
