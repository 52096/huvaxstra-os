import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.FormLayout {
    id: root
    property alias cfg_showBot: showBotCheck.checked
    property alias cfg_showStars: showStarsCheck.checked
    property alias cfg_showRipples: showRipplesCheck.checked
    property alias cfg_ecoMode: ecoModeCheck.checked

    QQC2.CheckBox {
        id: showBotCheck
        Kirigami.FormData.label: "HUVI-BOT Companion:"
        text: "Let HUVI-BOT roam across the twilight sky"
    }

    QQC2.CheckBox {
        id: showStarsCheck
        Kirigami.FormData.label: "Night Sky:"
        text: "Enable twinkling stars and observatory lamp glow"
    }

    QQC2.CheckBox {
        id: showRipplesCheck
        Kirigami.FormData.label: "Lake Water:"
        text: "Interactive shimmer ripples under pointer"
    }

    QQC2.CheckBox {
        id: ecoModeCheck
        Kirigami.FormData.label: "Performance:"
        text: "Eco mode (slower animations to save battery/CPU)"
    }
}
