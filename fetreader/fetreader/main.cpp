#include <QCoreApplication>
#include "fetfile.h"
#include "reporting.h"
#include <QFileInfo>

int main(int argc, char *argv[])
{
    QCoreApplication a(argc, argv);

    if ( argc != 2 ) {
        error(QCoreApplication::translate("main", "need_one_argument__path_to_FET_file"));
        return 1;
    }

    QFileInfo finfo{argv[1]};
    QString fpath{finfo.absoluteFilePath()};
    if ( !finfo.isReadable() ) {
        qDebug() << "Error: file not readable:" << fpath;
        return 1;
    }

    FetFile fetfile;
    if ( fetfile.readFile(fpath) ) {
        auto bdir = finfo.absolutePath();
        auto bname = finfo.completeBaseName();
        fetfile.writeFile(bdir + "/" + bname + "_x.fet");
    }

    return 0;
}
