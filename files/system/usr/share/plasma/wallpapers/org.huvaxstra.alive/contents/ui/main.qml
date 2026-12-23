import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    readonly property bool showBot: root.configuration.showBot
    readonly property bool showStars: root.configuration.showStars
    readonly property bool showRipples: root.configuration.showRipples
    readonly property bool ecoMode: root.configuration.ecoMode

    // Base nostalgic observatory wallpaper
    Image {
        id: bgImage
        anchors.fill: parent
        source: "file:///usr/share/wallpapers/Huvaxstra/contents/images/1920x1080.jpg"
        fillMode: Image.PreserveAspectCrop
        smooth: true
        asynchronous: true
    }

    // Gentle twinkling stars in the upper twilight sky
    Repeater {
        model: root.showStars ? 26 : 0
        delegate: Rectangle {
            required property int index
            readonly property real fx: ((index * 37 + 13) % 97) / 100.0
            readonly property real fy: ((index * 29 + 7) % 48) / 100.0
            x: root.width * fx
            y: root.height * fy
            width: index % 5 === 0 ? 3 : 2
            height: width
            radius: 1
            color: index % 6 === 0 ? "#6fd6e8" : (index % 7 === 0 ? "#ecc77e" : "#f3efe6")
            opacity: 0.25

            SequentialAnimation on opacity {
                loops: Animation.Infinite
                running: root.showStars
                PauseAnimation { duration: (index * 410) % 2800 }
                NumberAnimation {
                    to: 0.92
                    duration: root.ecoMode ? 2400 : 1200
                    easing.type: Easing.InOutSine
                }
                NumberAnimation {
                    to: 0.18
                    duration: root.ecoMode ? 2800 : 1400
                    easing.type: Easing.InOutSine
                }
            }
        }
    }

    // Subtle warm amber glow over the observatory tower window
    Rectangle {
        id: towerGlow
        visible: root.showStars
        width: 22
        height: 22
        radius: 11
        color: "#e5b869"
        opacity: 0.16
        x: root.width * 0.635 - width / 2
        y: root.height * 0.745 - height / 2

        SequentialAnimation on opacity {
            loops: Animation.Infinite
            running: root.showStars
            NumberAnimation { to: 0.30; duration: root.ecoMode ? 3200 : 1800; easing.type: Easing.InOutSine }
            NumberAnimation { to: 0.12; duration: root.ecoMode ? 3600 : 2100; easing.type: Easing.InOutSine }
        }
    }

    // Interactive lake shimmer ripple following mouse in the lower quarter
    Item {
        id: rippleLayer
        anchors.fill: parent
        visible: root.showRipples

        property real mx: root.width * 0.5
        property real my: root.height * 0.90

        Rectangle {
            id: rippleLine
            x: rippleLayer.mx - width / 2
            y: Math.max(root.height * 0.86, rippleLayer.my) - 2
            width: 58
            height: 3
            radius: 2
            color: "#6fd6e8"
            opacity: 0.0

            SequentialAnimation on opacity {
                id: rippleAnim
                running: false
                NumberAnimation { to: 0.65; duration: 120 }
                NumberAnimation { to: 0.0; duration: 900; easing.type: Easing.OutQuad }
            }
        }

        HoverHandler {
            enabled: root.showRipples
            onPointChanged: {
                if (point.position.y > root.height * 0.76) {
                    rippleLayer.mx = point.position.x;
                    rippleLayer.my = point.position.y;
                    if (!rippleAnim.running) {
                        rippleAnim.start();
                    }
                }
            }
        }
    }

    // Cute roaming HUVI-BOT companion gliding across the sky
    Item {
        id: huviBot
        visible: root.showBot
        width: 48
        height: 48
        x: root.width * 0.22
        y: root.height * 0.28

        property real targetX: root.width * 0.72
        property real targetY: root.height * 0.30
        property real facing: 1

        Behavior on x {
            NumberAnimation {
                duration: root.ecoMode ? 9000 : 5200
                easing.type: Easing.InOutSine
            }
        }
        Behavior on y {
            NumberAnimation {
                duration: root.ecoMode ? 9000 : 5200
                easing.type: Easing.InOutSine
            }
        }

        Image {
            anchors.fill: parent
            source: Qt.resolvedUrl("huvi-bot.svg")
            fillMode: Image.PreserveAspectFit
            smooth: false
            opacity: 0.96
            transform: Scale {
                origin.x: 24
                origin.y: 24
                xScale: huviBot.facing
                yScale: 1
            }

            SequentialAnimation on y {
                loops: Animation.Infinite
                running: root.showBot
                NumberAnimation { to: -6; duration: root.ecoMode ? 2200 : 1400; easing.type: Easing.InOutSine }
                NumberAnimation { to: 4; duration: root.ecoMode ? 2200 : 1400; easing.type: Easing.InOutSine }
            }
        }

        Rectangle {
            id: popBubble
            anchors.bottom: parent.top
            anchors.bottomMargin: 6
            anchors.horizontalCenter: parent.horizontalCenter
            width: popText.implicitWidth + 12
            height: 22
            radius: 6
            color: "#f3efe6"
            border.color: "#161028"
            border.width: 2
            opacity: 0

            Text {
                id: popText
                anchors.centerIn: parent
                text: "✨"
                font.pixelSize: 11
                color: "#161028"
            }

            SequentialAnimation on opacity {
                id: popAnim
                running: false
                NumberAnimation { to: 0.96; duration: 150 }
                PauseAnimation { duration: 1200 }
                NumberAnimation { to: 0.0; duration: 300 }
            }
        }

        function pickNext() {
            var nextX = Math.max(60, Math.random() * Math.max(120, root.width - 120));
            var nextY = Math.max(70, Math.random() * Math.max(120, root.height * 0.56));
            facing = nextX >= x ? 1 : -1;
            targetX = nextX;
            targetY = nextY;
            x = targetX;
            y = targetY;
        }

        Timer {
            interval: root.ecoMode ? 10500 : 6200
            running: root.showBot
            repeat: true
            triggeredOnStart: true
            onTriggered: huviBot.pickNext()
        }

        TapHandler {
            onTapped: {
                var notes = ["✨", "♥", "HUVI!", "ujust", "🌙"];
                popText.text = notes[Math.floor(Math.random() * notes.length)];
                popAnim.restart();
                huviBot.pickNext();
            }
        }
    }
}
