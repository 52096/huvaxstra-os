import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    readonly property string sceneId: root.configuration.scene || "observatory"
    readonly property bool liveSky: root.configuration.liveSky
    readonly property bool showBot: root.configuration.showBot
    readonly property bool showStars: root.configuration.showStars
    readonly property bool showRipples: root.configuration.showRipples
    readonly property bool showBeyt: root.configuration.showBeyt
    readonly property string beytPosition: root.configuration.beytPosition || "top-center"
    readonly property real beytScale: Math.max(0.7, Math.min(1.6, root.configuration.beytScale || 1.0))
    readonly property bool ecoMode: root.configuration.ecoMode
    readonly property real latDeg: root.configuration.latitude

    // Scene library — Iranian Heritage & Observatory nocturnal pixel-art landscapes
    readonly property var scenes: ({
        "observatory": {
            horizon: "horizon-layer.webp",
            staticImg: "1920x1080.jpg",
            heightFrac: 0.37,
            waterY: 0.78,
            reflection: true,
            lamps: [{ x: 0.629, y: 0.748, r: 22, c: "#e5b869" }]
        },
        "persepolis": {
            horizon: "horizon-persepolis.webp",
            staticImg: "persepolis.jpg",
            heightFrac: 0.347,
            waterY: 1.2,
            reflection: false,
            lamps: [
                { x: 0.551, y: 0.916, r: 24, c: "#ffba5a" },
                { x: 0.658, y: 0.912, r: 24, c: "#ffba5a" }
            ]
        },
        "siosepol": {
            horizon: "horizon-siosepol.webp",
            staticImg: "siosepol.jpg",
            heightFrac: 0.390,
            waterY: 0.84,
            reflection: true,
            lamps: [
                { x: 0.220, y: 0.792, r: 20, c: "#ffcb72" },
                { x: 0.381, y: 0.796, r: 20, c: "#ffcb72" },
                { x: 0.619, y: 0.796, r: 20, c: "#ffcb72" },
                { x: 0.779, y: 0.792, r: 20, c: "#ffcb72" }
            ]
        },
        "damavand": {
            horizon: "horizon-damavand.webp",
            staticImg: "damavand.jpg",
            heightFrac: 0.397,
            waterY: 0.88,
            reflection: true,
            lamps: [{ x: 0.639, y: 0.867, r: 18, c: "#ffcb72" }]
        },
        "azadi": {
            horizon: "horizon-azadi.webp",
            staticImg: "azadi.jpg",
            heightFrac: 0.485,
            waterY: 0.90,
            reflection: true,
            lamps: [{ x: 0.635, y: 0.873, r: 24, c: "#7ee8fa" }]
        },
        "persian-gulf": {
            horizon: "horizon-persian-gulf.webp",
            staticImg: "persian-gulf.jpg",
            heightFrac: 0.426,
            waterY: 0.79,
            reflection: true,
            lamps: [{ x: 0.557, y: 0.751, r: 18, c: "#ffd078" }]
        }
    })

    readonly property var activeScene: scenes[sceneId] || scenes["observatory"]

    // Real astronomical state updated every 30s
    property real sunElevDeg: -15
    property real sunFrac: 0.5
    property real moonElevDeg: 35
    property real moonFrac: 0.72
    property real moonPhase: 0.5
    property real moonIllum: 1.0
    property color skyTop: "#060a16"
    property color skyMid: "#0c162a"
    property color skyBot: "#16223a"
    property real dayFactor: 0.0
    property real starOpacity: 1.0
    property real sunOpacity: 0.0
    property real moonOpacity: 1.0

    // Interactive cursor tracking for stars & water ripples
    property real cursorX: -1000
    property real cursorY: -1000

    function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }
    function lerp(a, b, t) { return a + (b - a) * t; }
    function lerpCol(c1, c2, t) {
        return Qt.rgba(lerp(c1[0], c2[0], t) / 255, lerp(c1[1], c2[1], t) / 255, lerp(c1[2], c2[2], t) / 255, 1.0);
    }

    function updateAstronomy() {
        var now = new Date();
        var h = now.getHours() + now.getMinutes() / 60.0 + now.getSeconds() / 3600.0;
        var start = new Date(now.getFullYear(), 0, 0);
        var doy = Math.floor((now - start) / 86400000);
        var decl = 23.44 * Math.sin((2 * Math.PI / 365.0) * (doy - 81)) * Math.PI / 180.0;
        var lat = latDeg * Math.PI / 180.0;
        var ha = ((h - 12.0) * 15.0) * Math.PI / 180.0;
        var sinEl = Math.sin(lat) * Math.sin(decl) + Math.cos(lat) * Math.cos(decl) * Math.cos(ha);
        var elDeg = Math.asin(clamp(sinEl, -1, 1)) * 180.0 / Math.PI;

        var cosH0 = clamp(-Math.tan(lat) * Math.tan(decl), -0.99, 0.99);
        var halfDay = (Math.acos(cosH0) * 180.0 / Math.PI) / 15.0;
        var sunrise = 12.0 - halfDay;
        var sunset = 12.0 + halfDay;

        sunElevDeg = elDeg;
        sunFrac = (h - sunrise) / (sunset - sunrise);
        sunOpacity = clamp((elDeg + 6.0) / 10.0, 0, 1);
        dayFactor = clamp((elDeg + 6.0) / 24.0, 0, 1);
        starOpacity = clamp((-elDeg + 2.0) / 14.0, 0, 1);

        var stops = [
            { el: -18, top: [6, 10, 22],   mid: [12, 22, 42],   bot: [22, 34, 58] },
            { el: -8,  top: [11, 18, 38],  mid: [34, 42, 72],   bot: [106, 76, 98] },
            { el: -2,  top: [26, 40, 74],  mid: [108, 86, 118], bot: [218, 134, 108] },
            { el: 5,   top: [44, 86, 144], mid: [122, 148, 182],bot: [238, 182, 134] },
            { el: 16,  top: [48, 114, 188],mid: [104, 166, 218],bot: [192, 220, 238] },
            { el: 48,  top: [32, 98, 178], mid: [78, 152, 216], bot: [168, 210, 240] }
        ];
        var a = stops[0], b = stops[stops.length - 1];
        if (elDeg <= a.el) {
            skyTop = lerpCol(a.top, a.top, 0);
            skyMid = lerpCol(a.mid, a.mid, 0);
            skyBot = lerpCol(a.bot, a.bot, 0);
        } else if (elDeg >= b.el) {
            skyTop = lerpCol(b.top, b.top, 0);
            skyMid = lerpCol(b.mid, b.mid, 0);
            skyBot = lerpCol(b.bot, b.bot, 0);
        } else {
            for (var i = 0; i < stops.length - 1; i++) {
                if (elDeg >= stops[i].el && elDeg <= stops[i + 1].el) {
                    var t = (elDeg - stops[i].el) / (stops[i + 1].el - stops[i].el);
                    skyTop = lerpCol(stops[i].top, stops[i + 1].top, t);
                    skyMid = lerpCol(stops[i].mid, stops[i + 1].mid, t);
                    skyBot = lerpCol(stops[i].bot, stops[i + 1].bot, t);
                    break;
                }
            }
        }

        // Synodic lunar phase & approximate relative sky arc
        var synodic = 29.530588853;
        var epochMs = Date.UTC(2000, 0, 6, 18, 14, 0);
        var days = (now.getTime() - epochMs) / 86400000.0;
        moonPhase = (((days % synodic) + synodic) % synodic) / synodic;
        moonIllum = 0.5 * (1.0 - Math.cos(moonPhase * 2.0 * Math.PI));

        var moonHour = ((h - moonPhase * 24.0) % 24.0 + 24.0) % 24.0;
        var mHa = ((moonHour - 12.0) * 15.0) * Math.PI / 180.0;
        var mSin = Math.cos(lat) * Math.cos(mHa);
        moonElevDeg = Math.asin(clamp(mSin, -1, 1)) * 180.0 / Math.PI;
        moonFrac = (moonHour - 6.0) / 12.0;

        var mBase = clamp((moonElevDeg + 5.0) / 10.0, 0, 1);
        var daylightFade = clamp((elDeg - 5.0) / 25.0, 0, 1);
        moonOpacity = mBase * lerp(1.0, 0.34, daylightFade) * (0.28 + moonIllum * 0.72);
        moonCanvas.requestPaint();
    }

    function launchMeteor(sx, sy) {
        meteorItem.startX = sx;
        meteorItem.startY = sy;
        meteorItem.x = sx;
        meteorItem.y = sy;
        meteorAnim.restart();
    }

    Timer {
        interval: 30000
        running: root.liveSky
        repeat: true
        triggeredOnStart: true
        onTriggered: root.updateAstronomy()
    }

    // Occasional ambient shooting star at night
    Timer {
        interval: root.ecoMode ? 32000 : 19000
        running: root.showStars && (!root.liveSky || root.starOpacity > 0.35)
        repeat: true
        onTriggered: {
            var sx = root.width * (0.12 + Math.random() * 0.45);
            var sy = root.height * (0.06 + Math.random() * 0.28);
            root.launchMeteor(sx, sy);
        }
    }

    Component.onCompleted: updateAstronomy()

    // Track cursor globally for star glow & water ripples
    HoverHandler {
        onPointChanged: {
            root.cursorX = point.position.x;
            root.cursorY = point.position.y;
            if (root.showRipples && point.position.y > root.height * root.activeScene.waterY) {
                rippleLayer.mx = point.position.x;
                rippleLayer.my = point.position.y;
                if (!rippleAnim.running) rippleAnim.start();
            }
        }
    }

    // Click open sky to launch a shooting star
    TapHandler {
        onTapped: function(eventPoint) {
            if (eventPoint.position.y < root.height * 0.65 && root.showStars) {
                root.launchMeteor(eventPoint.position.x, eventPoint.position.y);
            }
        }
    }

    // Fallback static wallpaper when liveSky is disabled
    Image {
        anchors.fill: parent
        visible: !root.liveSky
        source: "file:///usr/share/wallpapers/Huvax/contents/images/" + root.activeScene.staticImg
        fillMode: Image.PreserveAspectCrop
        smooth: true
    }

    // Dynamic real-time sky gradient
    Rectangle {
        anchors.fill: parent
        visible: root.liveSky
        gradient: Gradient {
            GradientStop { position: 0.0; color: root.skyTop }
            GradientStop { position: 0.56; color: root.skyMid }
            GradientStop { position: 1.0; color: root.skyBot }
        }
    }

    // Twinkling & cursor-reactive stars (fade cleanly out in daylight)
    Item {
        anchors.fill: parent
        visible: root.showStars
        opacity: root.liveSky ? root.starOpacity : 0.9

        Repeater {
            model: root.showStars ? 48 : 0
            delegate: Rectangle {
                id: starDot
                required property int index
                readonly property real fx: ((index * 37 + 13) % 97) / 100.0
                readonly property real fy: ((index * 29 + 7) % 52) / 100.0
                readonly property real dx: x - root.cursorX
                readonly property real dy: y - root.cursorY
                readonly property real nearCursor: root.clamp(1.0 - Math.sqrt(dx * dx + dy * dy) / 135.0, 0.0, 1.0)

                x: root.width * fx
                y: root.height * fy
                width: (index % 6 === 0 ? 3 : 2) + nearCursor * 2.0
                height: width
                radius: width / 2
                color: index % 6 === 0 ? "#9be8ff" : (index % 7 === 0 ? "#f6d894" : "#f8f5e8")
                property real twinkle: 0.35
                opacity: Math.min(1.0, twinkle + nearCursor * 0.55)

                SequentialAnimation on twinkle {
                    loops: Animation.Infinite
                    running: root.showStars && (!root.liveSky || root.starOpacity > 0.05)
                    PauseAnimation { duration: (index * 390) % 2800 }
                    NumberAnimation { to: 0.95; duration: root.ecoMode ? 2400 : 1200; easing.type: Easing.InOutSine }
                    NumberAnimation { to: 0.18; duration: root.ecoMode ? 2800 : 1400; easing.type: Easing.InOutSine }
                }
            }
        }
    }

    // Interactive shooting star (click sky or ambient at night)
    Item {
        id: meteorItem
        property real startX: 160
        property real startY: 80
        opacity: 0
        rotation: 24
        width: 110
        height: 3

        Rectangle {
            anchors.fill: parent
            radius: 2
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0.0; color: "transparent" }
                GradientStop { position: 0.72; color: "#a8eaff" }
                GradientStop { position: 1.0; color: "#fff7da" }
            }
        }

        ParallelAnimation {
            id: meteorAnim
            NumberAnimation { target: meteorItem; property: "x"; from: meteorItem.startX; to: meteorItem.startX + 340; duration: 760; easing.type: Easing.OutQuad }
            NumberAnimation { target: meteorItem; property: "y"; from: meteorItem.startY; to: meteorItem.startY + 150; duration: 760; easing.type: Easing.OutQuad }
            SequentialAnimation {
                NumberAnimation { target: meteorItem; property: "opacity"; to: 0.96; duration: 100 }
                NumberAnimation { target: meteorItem; property: "opacity"; to: 0.0; duration: 660; easing.type: Easing.InQuad }
            }
        }
    }

    // Moving Sun along real solar arc
    Item {
        id: sunOrb
        visible: root.liveSky && root.sunOpacity > 0.01
        opacity: root.sunOpacity
        width: 140
        height: 140
        x: root.width * (0.10 + root.sunFrac * 0.80) - width / 2
        y: root.height * (0.72 - root.clamp((root.sunElevDeg + 6) / 72.0, 0, 1) * 0.58) - height / 2

        Rectangle {
            anchors.centerIn: parent
            width: 140; height: 140; radius: 70
            color: root.sunElevDeg < 12 ? "#ffad60" : "#ffe8a3"
            opacity: 0.22
        }
        Rectangle {
            anchors.centerIn: parent
            width: 82; height: 82; radius: 41
            color: root.sunElevDeg < 12 ? "#ffc97a" : "#fff1bd"
            opacity: 0.45
        }
        Rectangle {
            anchors.centerIn: parent
            width: 46; height: 46; radius: 23
            color: "#fffdf0"
        }
    }

    // Real Moon Phase & Position (drawn via universal Canvas scale+arc)
    Canvas {
        id: moonCanvas
        visible: root.liveSky && root.moonOpacity > 0.02
        opacity: root.moonOpacity
        width: 72
        height: 72
        x: root.width * (0.10 + root.moonFrac * 0.80) - width / 2
        y: root.height * (0.72 - root.clamp((root.moonElevDeg + 5) / 68.0, 0, 1) * 0.56) - height / 2

        onPaint: {
            var ctx = getContext("2d");
            ctx.clearRect(0, 0, width, height);
            var cx = width / 2;
            var cy = height / 2;
            var r = 24;

            ctx.beginPath();
            ctx.arc(cx, cy, r + 9, 0, 2 * Math.PI);
            ctx.fillStyle = "rgba(215, 232, 255, 0.14)";
            ctx.fill();

            ctx.beginPath();
            ctx.arc(cx, cy, r, 0, 2 * Math.PI);
            ctx.fillStyle = "rgba(18, 28, 48, 0.55)";
            ctx.fill();

            var p = root.moonPhase;
            if (p < 0.015 || p > 0.985) return;

            ctx.save();
            ctx.beginPath();
            ctx.arc(cx, cy, r, 0, 2 * Math.PI);
            ctx.clip();

            var angle = p * 2.0 * Math.PI;
            var k = Math.cos(angle);
            var waxing = p <= 0.5;

            ctx.fillStyle = "#f5efd9";
            if (Math.abs(p - 0.5) < 0.015) {
                ctx.beginPath();
                ctx.arc(cx, cy, r, 0, 2 * Math.PI);
                ctx.fill();
            } else if (waxing) {
                ctx.beginPath();
                ctx.arc(cx, cy, r, -Math.PI / 2, Math.PI / 2, false);
                ctx.closePath();
                ctx.fill();
                ctx.save();
                if (k > 0) ctx.globalCompositeOperation = "destination-out";
                ctx.translate(cx, cy);
                ctx.scale(Math.max(0.01, Math.abs(k)), 1.0);
                ctx.beginPath();
                ctx.arc(0, 0, r, 0, 2 * Math.PI);
                ctx.fill();
                ctx.restore();
            } else {
                ctx.beginPath();
                ctx.arc(cx, cy, r, Math.PI / 2, 1.5 * Math.PI, false);
                ctx.closePath();
                ctx.fill();
                ctx.save();
                if (k > 0) ctx.globalCompositeOperation = "destination-out";
                ctx.translate(cx, cy);
                ctx.scale(Math.max(0.01, Math.abs(k)), 1.0);
                ctx.beginPath();
                ctx.arc(0, 0, r, 0, 2 * Math.PI);
                ctx.fill();
                ctx.restore();
            }
            ctx.restore();
        }
    }

    // Subtle drifting retro clouds
    Repeater {
        model: root.liveSky ? 4 : 0
        delegate: Rectangle {
            required property int index
            width: 84 + index * 28
            height: 14
            radius: 7
            y: root.height * (0.14 + index * 0.09)
            color: root.sunElevDeg < 10 && root.sunElevDeg > -6 ? "#ffd2b3" : "#f0f7ff"
            opacity: 0.08 + root.dayFactor * 0.24

            NumberAnimation on x {
                from: -220
                to: root.width + 220
                duration: (root.ecoMode ? 110000 : 68000) + index * 19000
                loops: Animation.Infinite
            }
        }
    }

    // Active heritage horizon cutout WebP (no double moon!)
    Image {
        id: horizonLayer
        visible: root.liveSky
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: Math.max(220, Math.min(480, root.height * root.activeScene.heightFrac))
        source: "file:///usr/share/wallpapers/Huvax/contents/images/" + root.activeScene.horizon
        fillMode: Image.PreserveAspectCrop
        verticalAlignment: Image.AlignBottom
        smooth: true
    }

    // Dynamic water reflection tracking sun or moon
    Rectangle {
        visible: root.liveSky && root.activeScene.reflection && (root.sunOpacity > 0.22 || root.moonOpacity > 0.18)
        anchors.bottom: parent.bottom
        width: 170
        height: Math.max(85, root.height * 0.16)
        radius: 85
        x: root.width * root.clamp(root.sunOpacity > 0.22 ? (0.10 + root.sunFrac * 0.80) : (0.10 + root.moonFrac * 0.80), 0.12, 0.88) - width / 2
        color: root.sunOpacity > 0.22 ? "#ffd384" : "#8fdfff"
        opacity: root.sunOpacity > 0.22 ? (0.22 * root.sunOpacity) : (0.16 * root.moonOpacity)
    }

    // Scene-specific dusk/night lantern / brazier / arch lights
    Repeater {
        model: root.showStars && (!root.liveSky || root.dayFactor < 0.48) ? root.activeScene.lamps : []
        delegate: Rectangle {
            required property var modelData
            required property int index
            width: modelData.r * 2
            height: modelData.r * 2
            radius: modelData.r
            color: modelData.c
            opacity: 0.16
            x: root.width * modelData.x - width / 2
            y: root.height * modelData.y - height / 2

            SequentialAnimation on opacity {
                loops: Animation.Infinite
                running: true
                PauseAnimation { duration: index * 320 }
                NumberAnimation { to: 0.34; duration: root.ecoMode ? 3200 : 1700; easing.type: Easing.InOutSine }
                NumberAnimation { to: 0.12; duration: root.ecoMode ? 3600 : 2000; easing.type: Easing.InOutSine }
            }
        }
    }

    // Interactive expanding water shimmer ripple following mouse
    Item {
        id: rippleLayer
        anchors.fill: parent
        visible: root.showRipples && root.activeScene.waterY < 1.0
        property real mx: root.width * 0.5
        property real my: root.height * 0.90

        Rectangle {
            id: rippleRing
            x: rippleLayer.mx - width / 2
            y: Math.max(root.height * (root.activeScene.waterY + 0.04), rippleLayer.my) - height / 2
            width: 30
            height: 6
            radius: 3
            color: "transparent"
            border.width: 2
            border.color: root.sunOpacity > 0.3 ? "#ffd98a" : "#6fd6e8"
            opacity: 0.0

            ParallelAnimation {
                id: rippleAnim
                running: false
                NumberAnimation { target: rippleRing; property: "width"; from: 22; to: 112; duration: 920; easing.type: Easing.OutQuad }
                NumberAnimation { target: rippleRing; property: "height"; from: 4; to: 16; duration: 920; easing.type: Easing.OutQuad }
                SequentialAnimation {
                    NumberAnimation { target: rippleRing; property: "opacity"; to: 0.72; duration: 120 }
                    NumberAnimation { target: rippleRing; property: "opacity"; to: 0.0; duration: 800; easing.type: Easing.OutQuad }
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

        property real facing: 1

        Behavior on x { NumberAnimation { duration: root.ecoMode ? 9000 : 5200; easing.type: Easing.InOutSine } }
        Behavior on y { NumberAnimation { duration: root.ecoMode ? 9000 : 5200; easing.type: Easing.InOutSine } }

        Image {
            anchors.fill: parent
            source: Qt.resolvedUrl("huvi-bot.svg")
            fillMode: Image.PreserveAspectFit
            smooth: false
            opacity: 0.96
            transform: Scale { origin.x: 24; origin.y: 24; xScale: huviBot.facing; yScale: 1 }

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

            Text { id: popText; anchors.centerIn: parent; text: "✨"; font.pixelSize: 11; color: "#161028" }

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
            x = nextX;
            y = nextY;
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
                var notes = ["✨", "♥", "HUVI!", "ujust", "🌙", "فردوسی"];
                popText.text = notes[Math.floor(Math.random() * notes.length)];
                popAnim.restart();
                huviBot.pickNext();
            }
        }
    }

    // Customizable & Draggable Ferdowsi Shahnameh couplet card
    Item {
        id: beytCard
        visible: root.showBeyt
        width: Math.min(root.width * 0.86, beytCol.implicitWidth + 44)
        height: beytCol.implicitHeight + 26

        readonly property var curated: [
            ["توانا بود هر که دانا بود", "ز دانش دل پیر برنا بود"],
            ["پی افکندم از نظم کاخی بلند", "که از باد و باران نیابد گزند"],
            ["بناهای آباد گردد خراب", "ز باران و از تابش آفتاب"],
            ["به نام خداوند جان و خرد", "کزین برتر اندیشه برنگذرد"],
            ["جهان یادگار است و ما رفتنی", "به گیتی نماند به جز مردمی"],
            ["بیا تا جهان را به بد نسپریم", "به کوشش همه دست نیکی بریم"],
            ["نماند همی نیک و بد پایدار", "همان به که نیکی بود یادگار"],
            ["خرد رهنمای و خرد دلگشای", "خرد دست گیرد به هر دو سرای"],
            ["چو ایران نباشد تن من مباد", "بدین بوم و بر زنده یک تن مباد"],
            ["ز بهر بر و بوم و پیوند خویش", "زن و کودک خرد و فرزند خویش"],
            ["اگر تندبادی برآید ز کنج", "به خاک افکند نارسیده ترنج"],
            ["چنین است رسم سرای درشت", "گهی پشت بر زین و گهی زین به پشت"],
            ["به دانش گرای و به دانش بکوش", "چو دانا شوی چشم جان برفروش"],
            ["میآزار موری که دانه‌کش است", "که جان دارد و جان شیرین خوش است"],
            ["همه سر به سر تن به کشتن دهیم", "از آن به که کشور به دشمن دهیم"],
            ["دریغ است ایران که ویران شود", "کنام پلنگان و شیران شود"]
        ]
        property int dayIdx: Math.floor(Date.now() / 86400000) % curated.length
        property bool isDragging: false

        function presetCoords() {
            switch (root.beytPosition) {
                case "top-left":     return { x: 0.22, y: 0.14 };
                case "top-right":    return { x: 0.78, y: 0.14 };
                case "center":       return { x: 0.50, y: 0.42 };
                case "bottom-left":  return { x: 0.22, y: 0.74 };
                case "bottom-right": return { x: 0.78, y: 0.74 };
                case "custom":       return { x: root.clamp(root.configuration.beytX, 0.08, 0.92), y: root.clamp(root.configuration.beytY, 0.06, 0.86) };
                default:             return { x: 0.50, y: 0.13 };
            }
        }

        function applyPresetPos() {
            if (isDragging || root.width <= 0 || root.height <= 0) return;
            var p = presetCoords();
            x = root.clamp(root.width * p.x - width / 2, 16, Math.max(16, root.width - width - 16));
            y = root.clamp(root.height * p.y - height / 2, 16, Math.max(16, root.height - height - 16));
        }

        Component.onCompleted: applyPresetPos()
        onWidthChanged: applyPresetPos()
        onHeightChanged: applyPresetPos()
        Connections {
            target: root
            function onWidthChanged() { beytCard.applyPresetPos(); }
            function onHeightChanged() { beytCard.applyPresetPos(); }
            function onBeytPositionChanged() { beytCard.applyPresetPos(); }
        }

        Rectangle {
            id: beytBg
            anchors.fill: parent
            radius: 14
            color: root.dayFactor > 0.5
                ? Qt.rgba(6 / 255, 11 / 255, 22 / 255, 0.42)
                : Qt.rgba(6 / 255, 11 / 255, 22 / 255, 0.28)
            border.color: beytCard.isDragging || beytHover.hovered
                ? Qt.rgba(236 / 255, 199 / 255, 126 / 255, 0.72)
                : Qt.rgba(236 / 255, 199 / 255, 126 / 255, 0.28)
            border.width: beytCard.isDragging ? 2 : 1
        }

        Column {
            id: beytCol
            anchors.centerIn: parent
            spacing: Math.round(4 * root.beytScale)
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: beytCard.curated[beytCard.dayIdx][0]
                color: "#f8e8be"
                font.family: "Vazirmatn"
                font.pixelSize: Math.round(16 * root.beytScale)
                font.weight: Font.Bold
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: beytCard.curated[beytCard.dayIdx][1]
                color: "#d9f0fa"
                font.family: "Vazirmatn"
                font.pixelSize: Math.round(15 * root.beytScale)
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: beytHover.hovered
                    ? "✦ کلیک: بیت بعدی · بکشید برای جابه‌جایی"
                    : "— حکیم ابوالقاسم فردوسی · شاهنامه"
                color: "#c8b37b"
                font.family: "Vazirmatn"
                font.pixelSize: Math.max(10, Math.round(11 * root.beytScale))
                opacity: 0.88
            }
        }

        HoverHandler { id: beytHover }

        DragHandler {
            id: beytDrag
            target: beytCard
            onActiveChanged: {
                beytCard.isDragging = active;
                if (!active && root.width > 0 && root.height > 0) {
                    var cx = root.clamp((beytCard.x + beytCard.width / 2) / root.width, 0.08, 0.92);
                    var cy = root.clamp((beytCard.y + beytCard.height / 2) / root.height, 0.06, 0.86);
                    root.configuration.beytX = cx;
                    root.configuration.beytY = cy;
                    root.configuration.beytPosition = "custom";
                }
            }
        }

        TapHandler {
            onTapped: beytCard.dayIdx = (beytCard.dayIdx + 1) % beytCard.curated.length
        }
    }
}
