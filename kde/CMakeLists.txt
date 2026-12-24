cmake_minimum_required(VERSION 3.21)
project(slant VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

include(GNUInstallDirs)
include(CTest)
find_package(Qt6 6.6 REQUIRED COMPONENTS Core DBus Gui Quick)
find_package(KF6Config REQUIRED)
qt_standard_project_setup(REQUIRES 6.6)
if(QT_KNOWN_POLICY_QTP0004)
    qt_policy(SET QTP0004 NEW)
endif()

add_compile_options(-Wall -Wextra -Wpedantic)
add_compile_definitions(QT_NO_CAST_FROM_ASCII QT_NO_CAST_TO_ASCII QT_NO_KEYWORDS)

find_program(QSB NAMES qsb qsb-qt6 HINTS "${QT6_INSTALL_PREFIX}/${QT6_INSTALL_BINS}" REQUIRED)
set(card_shader "${CMAKE_CURRENT_BINARY_DIR}/card.frag.qsb")
add_custom_command(
    OUTPUT "${card_shader}"
    COMMAND "${QSB}" --glsl "100 es,120,150" --hlsl 50 --msl 12 -O
            -o "${card_shader}" "${CMAKE_CURRENT_SOURCE_DIR}/shaders/card.frag"
    DEPENDS shaders/card.frag
    VERBATIM)
set_source_files_properties("${card_shader}" PROPERTIES QT_RESOURCE_ALIAS card.frag.qsb)

qt_add_library(slantui STATIC)
qt_add_qml_module(slantui
    URI Slant
    VERSION 1.0
    OUTPUT_DIRECTORY "${CMAKE_CURRENT_BINARY_DIR}/Slant"
    SOURCES
        src/clockwidget.cpp src/clockwidget.h
        src/imagecache.cpp src/imagecache.h
        src/imageprovider.cpp src/imageprovider.h
        src/library.cpp src/library.h
        src/textcolor.cpp src/textcolor.h
        src/wallpaper.cpp src/wallpaper.h
    QML_FILES qml/Backdrop.qml qml/Card.qml qml/Main.qml qml/Picker.qml qml/PreviewStack.qml
    RESOURCES "${card_shader}")
target_include_directories(slantui PUBLIC src)
target_link_libraries(slantui PUBLIC Qt6::Core Qt6::DBus Qt6::Gui Qt6::Quick KF6::ConfigCore)

qt_add_executable(slant src/main.cpp src/instance.h)
target_link_libraries(slant PRIVATE slantui slantuiplugin)
target_compile_definitions(slant PRIVATE SLANT_VERSION="${PROJECT_VERSION}")

set(app_id io.github.aayush_0109.Slant)
configure_file(data/${app_id}.desktop.in ${app_id}.desktop @ONLY)
install(TARGETS slant RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/${app_id}.desktop"
        DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES data/${app_id}.svg
        DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps)

if(BUILD_TESTING)
    add_subdirectory(tests)
endif()
