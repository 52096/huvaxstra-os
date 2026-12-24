import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.FormLayout {
    id: root
    property alias cfg_liveSky: liveSkyCheck.checked
    property alias cfg_showBot: showBotCheck.checked
    property alias cfg_showStars: showStarsCheck.checked
    property alias cfg_showRipples: showRipplesCheck.checked
    property alias cfg_showBeyt: showBeytCheck.checked
    property alias cfg_ecoMode: ecoModeCheck.checked
    property alias cfg_latitude: latSpin.value

    QQC2.CheckBox {
        id: liveSkyCheck
        Kirigami.FormData.label: "Live Day/Night Sky:"
        text: "Real sun arc, sky colors, and lunar phase based on local time"
    }

    QQC2.SpinBox {
        id: latSpin
        Kirigami.FormData.label: "Latitude (°N):"
        from: -60
        to: 60
        stepSize: 1
        editable: true
    }

    QQC2.CheckBox {
        id: showBotCheck
        Kirigami.FormData.label: "HUVI-BOT Companion:"
        text: "Let HUVI-BOT roam across the sky"
    }

    QQC2.CheckBox {
        id: showStarsCheck
        Kirigami.FormData.label: "Night Sky:"
        text: "Twinkling stars and observatory lamp glow at dusk/night"
    }

    QQC2.CheckBox {
        id: showRipplesCheck
        Kirigami.FormData.label: "Lake Water:"
        text: "Interactive shimmer ripples under pointer"
    }

    QQC2.CheckBox {
        id: showBeytCheck
        Kirigami.FormData.label: "Shahnameh Quote:"
        text: "Show subtle daily Ferdowsi couplet on the desktop"
    }

    QQC2.CheckBox {
        id: ecoModeCheck
        Kirigami.FormData.label: "Performance:"
        text: "Eco mode (slower animations to save battery/CPU)"
    }
}
