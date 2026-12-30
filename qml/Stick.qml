// SPDX-License-Identifier: MIT
// A stick from above: the knob follows it, and is lit while the stick is pressed.
import QtQuick 2.0

Rectangle {
    id: stick
    property int across: 0      // -32768 to 32767, right and up are positive
    property int up: 0
    property bool held: false
    readonly property real reach: 28
    width: 116; height: 116; radius: 58
    color: "#242424"
    border.width: 2; border.color: "#6a6a6a"
    Rectangle {
        objectName: "knob"
        width: 56; height: 56; radius: 28
        x: 30 + stick.across / 32768 * stick.reach
        y: 30 - stick.up / 32768 * stick.reach
        color: stick.held ? "#ff7800" : "#8a8a8a"
    }
}
