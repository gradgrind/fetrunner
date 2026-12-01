#ifndef REPORTING_H
#define REPORTING_H

#include <QObject>

class Reporting : QObject
{
    Q_OBJECT
public:
    Reporting();
};

void error(QString msg);

void info(QString msg);

#endif // REPORTING_H
