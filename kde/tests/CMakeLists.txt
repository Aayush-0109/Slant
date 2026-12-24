find_package(Qt6 REQUIRED COMPONENTS QuickTest Test)

qt_add_executable(tst_core tst_core.cpp)
target_link_libraries(tst_core PRIVATE slantui Qt6::Test)
add_test(NAME core COMMAND tst_core)

qt_add_executable(tst_picker tst_picker.cpp)
target_link_libraries(tst_picker PRIVATE slantui slantuiplugin Qt6::QuickTest)
add_test(NAME picker COMMAND tst_picker -input "${CMAKE_CURRENT_SOURCE_DIR}/tst_picker.qml")

set_tests_properties(core picker PROPERTIES ENVIRONMENT "QT_QPA_PLATFORM=offscreen;QML_XHR_ALLOW_FILE_READ=1" TIMEOUT 60)
