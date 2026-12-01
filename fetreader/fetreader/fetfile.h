#ifndef FETFILE_H
#define FETFILE_H

#include <QObject>
#include <QString>
#include <QList>
#include <QXmlStreamWriter>

// FET xml doesn't use attributes apart from the FET version tag.
struct xmlnode {
    QString xmltype; // empty for comment
    // Only one of text and children should be set (for FET files).
    QString text;
    QList<xmlnode> children;
};

class FetFile : public QObject
{
    Q_OBJECT

    xmlnode xmlTree;
    QXmlStreamWriter xmlWriter;

    void writeElement(const xmlnode& e);

public:
    explicit FetFile(QObject *parent = nullptr);

    bool readFile(const QString &filePath);
    bool writeFile(const QString& filePath);
};

#endif // FETFILE_H
