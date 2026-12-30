// SPDX-License-Identifier: MIT
// One button of the pad: lit while it is held.
import QtQuick 2.0

Rectangle {
    property bool held: false
    property string label: ""
    property color light: "#ff7800"
    width: 52; height: 52; radius: height / 2
    color: held ? light : "#303030"
    border.width: 2
    border.color: held ? light : "#6a6a6a"
    Text {
        anchors.centerIn: parent
        text: parent.label; textFormat: Text.PlainText
        color: parent.held ? "#000000" : "#e0e0e0"
        font.pixelSize: 24; font.bold: true
    }
}
