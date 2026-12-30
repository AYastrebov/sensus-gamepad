// SPDX-License-Identifier: MIT
// A trigger: it fills as far as it is pulled.
import QtQuick 2.0

Rectangle {
    id: trigger
    property int pulled: 0      // 0 to 1023
    property string label: ""
    width: 120; height: 34; radius: 8
    color: "#303030"
    border.width: 2; border.color: "#6a6a6a"
    Rectangle { x: 2; y: 2; height: 30; radius: 6; width: Math.max(0, Math.min(1, trigger.pulled / 1023)) * 116; color: "#ff7800" }
    Text { anchors.centerIn: parent; text: trigger.label; textFormat: Text.PlainText; color: "#ffffff"; font.pixelSize: 20 }
}
