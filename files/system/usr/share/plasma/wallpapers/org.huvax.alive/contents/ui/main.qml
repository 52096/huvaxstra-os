import QtQuick
import org.kde.plasma.plasmoid

WallpaperItem {
    id: root

    readonly property bool liveSky: root.configuration.liveSky
    readonly property bool showBot: root.configuration.showBot
    readonly property bool showStars: root.configuration.showStars
    readonly property bool showRipples: root.configuration.showRipples
    readonly property bool showBeyt: root.configuration.showBeyt
    readonly property bool ecoMode: root.configuration.ecoMode
    readonly property real latDeg: root.configuration.latitude

    // Real astronomical state updated every 30s
    property real sunElevDeg: -15
    property real sunFrac: 0.5
    property real moonElevDeg: 35
    property real moonFrac: 0.72
    property real moonPhase: 0.5   // 0=new, 0.25=first quarter, 0.5=full, 0.75=last quarter
    property real moonIllum: 1.0
    property color skyTop: "#060a16"
    property color skyMid: "#0c162a"
    property color skyBot: "#16223a"
    property real dayFactor: 0.0
    property real starOpacity: 1.0
    property real sunOpacity: 0.0
    property real moonOpacity: 1.0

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

        // Sky color stops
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

    Timer {
        interval: 30000
        running: root.liveSky
        repeat: true
        triggeredOnStart: true
        onTriggered: root.updateAstronomy()
    }

    Component.onCompleted: updateAstronomy()

    // Fallback static wallpaper when liveSky is disabled
    Image {
        anchors.fill: parent
        visible: !root.liveSky
        source: "file:///usr/share/wallpapers/Huvax/contents/images/1920x1080.jpg"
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

    // Twinkling stars (fade cleanly out in daylight)
    Item {
        anchors.fill: parent
        visible: root.showStars
        opacity: root.liveSky ? root.starOpacity : 0.9

        Repeater {
            model: root.showStars ? 42 : 0
            delegate: Rectangle {
                required property int index
                readonly property real fx: ((index * 37 + 13) % 97) / 100.0
                readonly property real fy: ((index * 29 + 7) % 52) / 100.0
                x: root.width * fx
                y: root.height * fy
                width: index % 6 === 0 ? 3 : 2
                height: width
                radius: 1
                color: index % 6 === 0 ? "#9be8ff" : (index % 7 === 0 ? "#f6d894" : "#f8f5e8")
                opacity: 0.25

                SequentialAnimation on opacity {
                    loops: Animation.Infinite
                    running: root.showStars && (!root.liveSky || root.starOpacity > 0.05)
                    PauseAnimation { duration: (index * 390) % 2800 }
                    NumberAnimation { to: 0.95; duration: root.ecoMode ? 2400 : 1200; easing.type: Easing.InOutSine }
                    NumberAnimation { to: 0.18; duration: root.ecoMode ? 2800 : 1400; easing.type: Easing.InOutSine }
                }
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

    // Real Moon Phase & Position (drawn accurately via Canvas)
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

            // Soft glow halo
            ctx.beginPath();
            ctx.arc(cx, cy, r + 9, 0, 2 * Math.PI);
            ctx.fillStyle = "rgba(215, 232, 255, 0.14)";
            ctx.fill();

            // Dark earthshine base disc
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
                // Lit right semicircle
                ctx.beginPath();
                ctx.arc(cx, cy, r, -Math.PI / 2, Math.PI / 2, false);
                ctx.closePath();
                ctx.fill();
                // Waxing gibbous adds left oval; waxing crescent carves inner right oval
                ctx.save();
                if (k > 0) ctx.globalCompositeOperation = "destination-out";
                ctx.translate(cx, cy);
                ctx.scale(Math.max(0.01, Math.abs(k)), 1.0);
                ctx.beginPath();
                ctx.arc(0, 0, r, 0, 2 * Math.PI);
                ctx.fill();
                ctx.restore();
            } else {
                // Lit left semicircle
                ctx.beginPath();
                ctx.arc(cx, cy, r, Math.PI / 2, 1.5 * Math.PI, false);
                ctx.closePath();
                ctx.fill();
                // Waning gibbous adds right oval; waning crescent carves inner left oval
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

    // Clean cutout foreground: pine ridges, mountains, observatory & lake (NO double moon!)
    Image {
        id: horizonLayer
        visible: root.liveSky
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: Math.max(220, Math.min(430, root.height * 0.37))
        source: "file:///usr/share/wallpapers/Huvax/contents/images/horizon-layer.webp"
        fillMode: Image.PreserveAspectCrop
        verticalAlignment: Image.AlignBottom
        smooth: true
    }

    // Dynamic lake reflection tracking sun or moon
    Rectangle {
        visible: root.liveSky && (root.sunOpacity > 0.22 || root.moonOpacity > 0.18)
        anchors.bottom: parent.bottom
        width: 170
        height: Math.max(90, root.height * 0.17)
        radius: 85
        x: root.width * root.clamp(root.sunOpacity > 0.22 ? (0.10 + root.sunFrac * 0.80) : (0.10 + root.moonFrac * 0.80), 0.12, 0.88) - width / 2
        color: root.sunOpacity > 0.22 ? "#ffd384" : "#8fdfff"
        opacity: root.sunOpacity > 0.22 ? (0.22 * root.sunOpacity) : (0.16 * root.moonOpacity)
    }

    // Warm observatory tower window glow (auto turns on at dusk/night!)
    Rectangle {
        id: towerGlow
        visible: root.showStars && (!root.liveSky || root.dayFactor < 0.45)
        width: 24
        height: 24
        radius: 12
        color: "#e5b869"
        opacity: 0.18
        x: root.width * 0.629 - width / 2
        y: root.height * 0.748 - height / 2

        SequentialAnimation on opacity {
            loops: Animation.Infinite
            running: towerGlow.visible
            NumberAnimation { to: 0.34; duration: root.ecoMode ? 3200 : 1800; easing.type: Easing.InOutSine }
            NumberAnimation { to: 0.12; duration: root.ecoMode ? 3600 : 2100; easing.type: Easing.InOutSine }
        }
    }

    // Interactive lake shimmer ripple following mouse
    Item {
        id: rippleLayer
        anchors.fill: parent
        visible: root.showRipples

        property real mx: root.width * 0.5
        property real my: root.height * 0.90

        Rectangle {
            x: rippleLayer.mx - width / 2
            y: Math.max(root.height * 0.86, rippleLayer.my) - 2
            width: 58
            height: 3
            radius: 2
            color: root.sunOpacity > 0.3 ? "#ffd98a" : "#6fd6e8"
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
                    if (!rippleAnim.running) rippleAnim.start();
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
                var notes = ["✨", "♥", "HUVI!", "ujust", "🌙"];
                popText.text = notes[Math.floor(Math.random() * notes.length)];
                popAnim.restart();
                huviBot.pickNext();
            }
        }
    }

    // Minimal daily Ferdowsi couplet floating softly in the upper sky
    Item {
        id: beytCard
        visible: root.showBeyt
        anchors.top: parent.top
        anchors.topMargin: Math.max(40, root.height * 0.08)
        anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(root.width * 0.82, beytCol.implicitWidth + 40)
        height: beytCol.implicitHeight + 24

        readonly property var curated: [
            ["توانا بود هر که دانا بود", "ز دانش دل پیر برنا بود"],
            ["پی افکندم از نظم کاخی بلند", "که از باد و باران نیابد گزند"],
            ["بناهای آباد گردد خراب", "ز باران و از تابش آفتاب"],
            ["به نام خداوند جان و خرد", "کزین برتر اندیشه برنگذرد"],
            ["جهان یادگار است و ما رفتنی", "به گیتی نماند به جز مردمی"],
            ["بیا تا جهان را به بد نسپریم", "به کوشش همه دست نیکی بریم"],
            ["نماند همی نیک و بد پایدار", "همان به که نیکی بود یادگار"],
            ["خرد رهنمای و خرد دلگشای", "خرد دست گیرد به هر دو سرای"]
        ]
        property int dayIdx: Math.floor(Date.now() / 86400000) % curated.length

        Rectangle {
            anchors.fill: parent
            radius: 12
            color: root.dayFactor > 0.5 ? Qt.rgba(6 / 255, 11 / 255, 22 / 255, 0.34) : Qt.rgba(6 / 255, 11 / 255, 22 / 255, 0.24)
            border.color: Qt.rgba(236 / 255, 199 / 255, 126 / 255, 0.28)
            border.width: 1
        }

        Column {
            id: beytCol
            anchors.centerIn: parent
            spacing: 4
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: beytCard.curated[beytCard.dayIdx][0]
                color: "#f8e8be"
                font.family: "Vazirmatn"
                font.pixelSize: 16
                font.weight: Font.Bold
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: beytCard.curated[beytCard.dayIdx][1]
                color: "#d9f0fa"
                font.family: "Vazirmatn"
                font.pixelSize: 15
            }
            Text {
                anchors.horizontalCenter: parent.horizontalCenter
                text: "— حکیم ابوالقاسم فردوسی · شاهنامه"
                color: "#c8b37b"
                font.family: "Vazirmatn"
                font.pixelSize: 11
                opacity: 0.85
            }
        }

        TapHandler {
            onTapped: beytCard.dayIdx = (beytCard.dayIdx + 1) % beytCard.curated.length
        }
    }
}
