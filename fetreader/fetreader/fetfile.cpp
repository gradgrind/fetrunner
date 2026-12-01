#include "fetfile.h"
#include "reporting.h"
#include <QXmlStreamReader>
#include <QFile>
#include <QFileInfo>

FetFile::FetFile(QObject *parent)
    : QObject{parent}
{}

bool FetFile::readFile(const QString& filePath)
{
    xmlTree = {};
    QList<xmlnode> xmlStack;
    qInfo() << "Reading:" << QFileInfo{filePath}.absoluteFilePath();
    QFile file(filePath);
    if ( !file.open(QIODevice::ReadOnly | QIODevice::Text) ) {
        error(tr("open_fet_file: %1").arg(file.errorString()));
        return false;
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
                    error(tr("element_outside_root_element: %1").arg(tag));
                    xmlTree = {};
                    return false;
                }

                if ( tag != "fet" ) {
                    error(tr("not_FET_file_bad_root_element: %1").arg(tag));
                    return false;
                }

                const auto alist = xmlReader.attributes();
                for ( const auto& a : alist ) {
                    if ( a.name() == "version" ) {
                        fetVersion = QString{a.value()};
                        //info(tr("FET_version: %1").arg(fetVersion));

                        //TODO--
                        info(tr("expected_attribute: %1=%2").arg(a.name(), a.value()));
                    } else {
                        error(tr("unexpected_attribute: %1=%2").arg(a.name(), a.value()));
                        return false;
                    }
                }

            } else {
                if ( !xmlReader.attributes().isEmpty() ) {
                    error(tr("element_has_attributes: %1").arg(xmlReader.name()));
                    return false;
                }
            }
            xmlStack.append(xmlnode{QString{tag}});
            current = &xmlStack[xmlStack.length() - 1];
            break;
        }
        case QXmlStreamReader::Characters:
            // In FET files there are elements whose whitespace is relevant, in particular the
            // <Separator> elements. So collect whitespace, but only use it when there are no
            // subelements.
            current->text.append(xmlReader.text());
            break;

        case QXmlStreamReader::EndElement: {
            auto tag0 = xmlReader.name();
            if ( !current ) {
                error(tr("element_end-tag_without_start-tag: %1").arg(tag0));
                return false;
            }
            // Note that the stack cannot be empty here.
            if ( tag0 != current->xmltype ) {
                error(tr("element_end-tag_[%1]_!=_start-tag_[%2]").arg(tag0, current->xmltype));
                return false;
            }
            // Check there is not text AS WELL AS subelements.
            if ( !current->children.isEmpty() ) {
                if ( !current->text.trimmed().isEmpty() ) {
                    error(tr("text_AND_subelements_in_element: %1").arg(tag0));
                    return false;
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
            error(tr("unexpected_token: %1").arg(xmlReader.tokenType()));
            return false;

        }

    }

    if (xmlReader.hasError()) {
        error(tr("XML_parsing_error: %1 (at line %2)").arg(xmlReader.errorString()).arg(xmlReader.lineNumber()));
        return false;
    }

    return true;
}

void FetFile::writeElement(const xmlnode& e)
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

bool FetFile::writeFile(const QString& filePath)
{
    auto absfile = QFileInfo{filePath}.absoluteFilePath();
    info(tr("Writing: %1").arg(absfile));
    QFile file(absfile);
    if ( !file.open(QIODevice::WriteOnly | QIODevice::Text) ) {
        error(tr("opening_file: %1").arg(file.errorString()));
        return false;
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
        error(tr("writing_XML_file_failed: %1\n  +++ %2").arg(absfile, xmlWriter.errorString()));
        return false;
    }
    return true;
}
