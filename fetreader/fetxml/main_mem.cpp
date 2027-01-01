#include <QCoreApplication>
#include <QXmlStreamReader>
#include <QXmlStreamWriter>
#include <QString>
#include <QFile>
#include <QFileInfo>
#include <QDebug>
#include <QList>

#include <fstream>
#include <iostream>
#include <unistd.h>


// FET xml doesn't use attributes apart from the FET version tag.
struct xmlnode {
    QString xmltype; // empty for comment
    // Only one of text and children should be set (for FET files).
    QString text;
    QList<xmlnode> children;
};

xmlnode xmlTree;

void readXmlFile(const QString& filePath) {
    xmlTree = {};
    QList<xmlnode> xmlStack;
    qInfo() << "Reading:" << QFileInfo{filePath}.absoluteFilePath();
    QFile file(filePath);
    if ( !file.open(QIODevice::ReadOnly | QIODevice::Text) ) {
        qDebug() << "Error opening file:" << file.errorString();
        return;
    }
    QXmlStreamReader xmlReader(&file);
    QString fetVersion;
    xmlnode* current{nullptr};
    while ( !xmlReader.atEnd() && !xmlReader.hasError() ) {
        QXmlStreamReader::TokenType token = xmlReader.readNext();
        switch ( token ) {

        case QXmlStreamReader::StartElement: {
            QString tag = QString{xmlReader.name()};
            if ( xmlStack.isEmpty() ) {

                if ( !xmlTree.xmltype.isEmpty() ) {
                    // This checks for elements after closure of the root element.
                    qDebug() << "Error: element outside root element:" << tag;
                    xmlTree = {};
                    return;
                }

                if ( tag != "fet" ) {
                    qDebug() << "Error: not FET file, bad root element:" << tag;
                    return;
                }

                const auto alist = xmlReader.attributes();
                for ( const auto& a : alist ) {
                    if ( a.name() == "version" ) {
                        fetVersion = QString{a.value()};
                        //qInfo() << "FET version:" << fetVersion;
                    } else {
                        qDebug() << "Error: unexpected attribute:" << a.name() << "=" << a.value();
                    }
                }

            } else {
                if ( !xmlReader.attributes().isEmpty() ) {
                    qDebug() << "Error: element has attributes:" << xmlReader.name();
                    return;
                }
            }
            xmlStack.append(xmlnode{QString{tag}});
            //qInfo() << "++" << tag;
            current = &xmlStack[xmlStack.length() - 1];

            for ( const auto& n : std::as_const(xmlStack) ) {
                //qInfo() << "!!!" << n.xmltype;
            }

            break;
        }
        case QXmlStreamReader::Characters:
            // In FET files there are elements whose whitespace is relevant, in particular the
            // <Separator> elements. So collect whitespace, but only use it when there are no
            // subelements.
            //qInfo() << "  §§" << xmlReader.text();
            current->text.append(xmlReader.text());
            break;

        case QXmlStreamReader::EndElement: {
            auto tag0 = xmlReader.name();
            //qInfo() << "--" << tag0 << xmlStack.length();
            if ( !current ) {
                qDebug() << "Error: element end-tag without start-tag:" << tag0;
                return;
            }
            // Note that the stack cannot be empty here.
            if ( tag0 != current->xmltype ) {
                qDebug() << "Error: element end-tag [" << tag0 << "] != start-tag [" << current->xmltype<< "]";
                return;
            }

            // Check there is not text AS WELL AS subelements.
            if ( !current->children.isEmpty() ) {
                if ( !current->text.trimmed().isEmpty() ) {
                    qDebug() << "Error: text AND subelements in element:" << tag0;
                    return;
                }
                current->text.clear();
            }

            if ( xmlStack.length() == 1 ) {
                // This is the result.
                xmlTree = xmlStack.takeLast();
                current = nullptr;
                xmlTree.text = fetVersion;  // use this field for the FET version
                // Continue reading to check for any (unexpected) further content.
            } else {
                // Add current to children of parent.
                current = &xmlStack[xmlStack.length() - 2];
                current->children.append(xmlStack.takeLast());
            }
            break;
        }

        case QXmlStreamReader::Comment:
            current->children.append({{}, QString{xmlReader.text()}});
            break;

        case QXmlStreamReader::StartDocument:
        case QXmlStreamReader::EndDocument:
            break;

        default:
            qDebug() << "Error: unexpected token:" << xmlReader.tokenType();

        }

    }

    if (xmlReader.hasError()) {
        qDebug() << "XML parsing error:" << xmlReader.errorString() << "at line" << xmlReader.lineNumber();
    }

    std::ifstream filex("/proc/self/statm");
    long virtualPages = 0;
    long residentPages = 0;

    if (!(filex >> virtualPages >> residentPages)) {
        std::cerr << "Could not read /proc/self/statm\n";
        return;
    }

    const long pageSize = sysconf(_SC_PAGESIZE);
    std::cout << "Virtual: " << virtualPages * pageSize << " bytes\n"
              << "Resident: " << residentPages * pageSize << " bytes\n";

}

QXmlStreamWriter xmlWriter;

void writeElement(const xmlnode& e)
{
    if ( e.xmltype.isEmpty() ) {
        // A comment
        xmlWriter.writeComment(e.text);
    } else if ( !e.children.isEmpty() ) {
        xmlWriter.writeStartElement(e.xmltype);
        for ( const auto& e1 : std::as_const(e.children) ) {
            writeElement(e1);
        }
        xmlWriter.writeEndElement();
    } else {
        xmlWriter.writeTextElement(e.xmltype, e.text);
    }
}

void writeXmlFile(const QString& filePath)
{
    auto absfile = QFileInfo{filePath}.absoluteFilePath();
    qInfo() << "Writing:" << absfile;
    QFile file(absfile);
    if ( !file.open(QIODevice::WriteOnly | QIODevice::Text) ) {
        qDebug() << "Error opening file:" << file.errorString();
        return;
    }
    xmlWriter.setDevice(&file);
    xmlWriter.setAutoFormatting(true);
    xmlWriter.setAutoFormattingIndent(2);
    xmlWriter.writeStartDocument();
    xmlWriter.writeStartElement(xmlTree.xmltype);
    xmlWriter.writeAttribute("version", xmlTree.text);
    for ( const auto& e : std::as_const(xmlTree.children) ) {
        writeElement(e);
    }
    xmlWriter.writeEndElement();
    xmlWriter.writeEndDocument();
    file.close();
    if ( xmlWriter.hasError() ) {
        qDebug() << "Error: Writing failed:" << absfile;
        qDebug() << "***" << xmlWriter.errorString();
    }
}

int main(int argc, char *argv[])
{
    QCoreApplication a(argc, argv);

    if ( argc != 2 ) {
        qDebug() << "Error: need one argument, the path to a FET file";
        return 1;
    }

    QFileInfo finfo{argv[1]};
    QString fpath{finfo.absoluteFilePath()};
    if ( !finfo.isReadable() ) {
        qDebug() << "Error: file not readable:" << fpath;
        return 1;
    }

    readXmlFile(fpath);

    // If xmlTree is set, write it to another file.
    if ( !xmlTree.xmltype.isEmpty() ) {
        auto bdir = finfo.absolutePath();
        auto bname = finfo.completeBaseName();
        writeXmlFile(bdir + "/" + bname + "_x.xml");
    }

    return 0;
}
