cmake_minimum_required(VERSION 3.19)
project(fetreader LANGUAGES CXX)

find_package(Qt6 6.5 REQUIRED COMPONENTS Core)

qt_standard_project_setup()

qt_add_executable(fetreader
    main.cpp
    fetfile.h fetfile.cpp
    reporting.h reporting.cpp
)

target_link_libraries(fetreader
    PRIVATE
        Qt::Core
)

install(TARGETS fetreader
    BUNDLE DESTINATION .
    RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR}
    LIBRARY DESTINATION ${CMAKE_INSTALL_LIBDIR}
)
