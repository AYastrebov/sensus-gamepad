// SPDX-License-Identifier: MIT
// Gamepad: the pad, drawn from above, with what is held lit. Qt 5.1: QtQuick 2.0 and ES5 only.
import QtQuick 2.0

Item {
    id: root
    width: 768
    height: 1024

    // set by the kit's host
    property int placeX: 0
    property int placeY: 0
    property int placeWidth: 0
    property int placeHeight: 0
    property int banner: 0
    property int full: 0
    signal wantsFullScreen()

    // set by host/gamepad.c
    property int status: 0      // 0 no pad, 1 a pad, 2 the driver is missing, 3 the unit refused it, 4 stopped after three bad tries
    property int error: 0
    property int buttons: 0     // client/ihupad.h
    property int lt: 0
    property int rt: 0
    property int lx: 0
    property int ly: 0
    property int rx: 0
    property int ry: 0
    signal again()

    Rectangle {
        x: root.placeX; y: root.placeY - root.banner
        width: root.placeWidth; height: root.banner
        visible: root.banner > 0
        color: "#181818"
        Image { id: logo; x: 28; anchors.bottom: parent.bottom; anchors.bottomMargin: 14; source: "logo.png" }
        Text {
            anchors.left: logo.right; anchors.leftMargin: 20; anchors.verticalCenter: logo.verticalCenter
            text: "Gamepad"; color: "#ffffff"; font.pixelSize: 44
        }
    }

    Rectangle {
        x: root.placeX; y: root.placeY
        width: root.placeWidth; height: root.placeHeight
        color: "#181818"
        clip: true

        Text {
            id: says
            objectName: "says"
            x: 28; y: root.full ? 60 : 12
            width: parent.width - 56 - (action.visible ? action.width + 20 : 0)
            wrapMode: Text.WordWrap
            textFormat: Text.PlainText
            color: "#ffffff"; font.pixelSize: 28
            text: root.status === 1 ? "Pad connected. Press its buttons."
                : root.status === 2 ? "The driver is missing. Install Gamepad again."
                : root.status === 3 ? "The unit refused the driver (error " + root.error + ")."
                : root.status === 4 ? "The pad was switched off after three failed starts."
                : "Plug an Xbox pad into the USB socket."
        }
        Button {
            id: action
            objectName: "again"
            visible: root.status !== 1
            anchors.right: parent.right; anchors.rightMargin: 28
            y: says.y - 4
            width: 180; height: 64
            label: "Try again"
            onTapped: root.again()
        }

        Item {
            id: pad
            objectName: "pad"
            width: 692; height: 300
            anchors.horizontalCenter: parent.horizontalCenter
            y: root.full ? 280 : 86
            opacity: root.status === 1 ? 1 : 0.35

            Trigger { objectName: "lt"; x: 40; label: "LT"; pulled: root.lt }
            Trigger { objectName: "rt"; x: 532; label: "RT"; pulled: root.rt }
            Key { objectName: "lb"; x: 180; width: 90; height: 34; radius: 8; label: "LB"; held: root.buttons & 0x1000 }
            Key { objectName: "rb"; x: 422; width: 90; height: 34; radius: 8; label: "RB"; held: root.buttons & 0x2000 }

            Stick { objectName: "left"; x: 20; y: 60; across: root.lx; up: root.ly; held: root.buttons & 0x4000 }
            Stick { objectName: "right"; x: 390; y: 178; across: root.rx; up: root.ry; held: root.buttons & 0x8000 }

            Key { objectName: "dup"; x: 240; y: 152; width: 44; height: 44; radius: 6; held: root.buttons & 0x100 }
            Key { objectName: "ddown"; x: 240; y: 248; width: 44; height: 44; radius: 6; held: root.buttons & 0x200 }
            Key { objectName: "dleft"; x: 192; y: 200; width: 44; height: 44; radius: 6; held: root.buttons & 0x400 }
            Key { objectName: "dright"; x: 288; y: 200; width: 44; height: 44; radius: 6; held: root.buttons & 0x800 }

            Key { objectName: "view"; x: 226; y: 74; width: 72; height: 40; label: "View"; held: root.buttons & 0x8 }
            Key { objectName: "xbox"; x: 320; y: 68; light: "#ffffff"; held: root.buttons & 0x10000 }
            Key { objectName: "menu"; x: 394; y: 74; width: 72; height: 40; label: "Menu"; held: root.buttons & 0x4 }

            Key { objectName: "y"; x: 584; y: 56; label: "Y"; light: "#ffc83d"; held: root.buttons & 0x80 }
            Key { objectName: "x"; x: 526; y: 108; label: "X"; light: "#4aa3ff"; held: root.buttons & 0x40 }
            Key { objectName: "b"; x: 642; y: 108; label: "B"; light: "#ff5c4d"; held: root.buttons & 0x20 }
            Key { objectName: "a"; x: 584; y: 160; label: "A"; light: "#5bd15b"; held: root.buttons & 0x10 }
        }
        Text {
            visible: root.full
            anchors.top: pad.bottom; anchors.topMargin: 60
            x: 28; width: parent.width - 56
            wrapMode: Text.WordWrap; textFormat: Text.PlainText
            color: "#b0b0b0"; font.pixelSize: 26
            text: "Games that know Gamepad use the pad by themselves. This page need not be open."
        }
    }
}
