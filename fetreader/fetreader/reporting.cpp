#include "reporting.h"
#include <QDebug>

Reporting::Reporting() {}

void error(QString msg)
{
    qDebug() << "** ERROR **" << msg;
}

void info(QString msg)
{
    qInfo() << "** INFO **" << msg;
}
