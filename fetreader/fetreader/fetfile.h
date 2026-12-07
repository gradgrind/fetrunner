#ifndef FETFILE_H
#define FETFILE_H

#include <QObject>
#include <QString>
#include <QList>
#include <QXmlStreamWriter>




struct name_base {
    QString Name;
    QString Long_Name;
};

struct node_base : name_base {
    QString Code;
    QString Comments;
};

struct Day : name_base {};
struct Hour : name_base {};
struct Subject : node_base {};
struct Activity_Tag : node_base
{
    bool Printable;
};
struct Teacher : node_base
{
    int Target_Number_of_Hours;
    QList<QPointer<void>> plist;
    QList<SubjectRef> Qualified_Subjects;
    // [<Qualified_Subject>AG</Qualified_Subject>]
}




struct fet {
    QString _version;
    QString Mode;
    QString Institution_Name;
    QString Comments;
    QList<Day> Days_List;
    QList<Hour> Hours_List;
    QList<Subject> Subjects_List;
    QList<Activity_Tag> Activity_Tags_List;
    QList<Teacher> Teachers_List;

<Students_List>
</Students_List>
<Activities_List>
</Activities_List>
<Buildings_List>
</Buildings_List>
<Rooms_List>
</Rooms_List>
<Time_Constraints_List>
</Time_Constraints_List>
<Space_Constraints_List>
</Space_Constraints_List>
<Timetable_Generation_Options_List> </Timetable_Generation_Options_List>
</fet>
};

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
