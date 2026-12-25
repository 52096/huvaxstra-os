import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Kirigami.FormLayout {
    id: root
    property string cfg_scene: "observatory"
    property alias cfg_liveSky: liveSkyCheck.checked
    property alias cfg_showBot: showBotCheck.checked
    property alias cfg_showStars: showStarsCheck.checked
    property alias cfg_showRipples: showRipplesCheck.checked
    property alias cfg_showBeyt: showBeytCheck.checked
    property string cfg_beytPosition: "top-center"
    property real cfg_beytX: 0.5
    property real cfg_beytY: 0.13
    property alias cfg_beytScale: beytScaleSlider.value
    property alias cfg_ecoMode: ecoModeCheck.checked
    property alias cfg_latitude: latSpin.value

    readonly property var sceneItems: [
        { id: "observatory",  label: "رصدخانه هووخشتره (Observatory)" },
        { id: "persepolis",   label: "تخت جمشید (Persepolis)" },
        { id: "siosepol",     label: "سی‌وسه‌پل (Si-o-Se-Pol)" },
        { id: "damavand",     label: "کوه دماوند (Mount Damavand)" },
        { id: "azadi",        label: "برج آزادی (Azadi Tower)" },
        { id: "persian-gulf", label: "خلیج فارس (Persian Gulf)" }
    ]

    readonly property var posItems: [
        { id: "top-center",    label: "بالا — وسط" },
        { id: "top-right",     label: "بالا — راست" },
        { id: "top-left",      label: "بالا — چپ" },
        { id: "center",        label: "مرکز صفحه" },
        { id: "bottom-right",  label: "پایین — راست" },
        { id: "bottom-left",   label: "پایین — چپ" },
        { id: "custom",        label: "دلخواه (کشیدن با ماوس)" }
    ]

    QQC2.ComboBox {
        id: sceneCombo
        Kirigami.FormData.label: "منظره (Scene):"
        textRole: "label"
        model: root.sceneItems
        Component.onCompleted: {
            for (var i = 0; i < root.sceneItems.length; i++) {
                if (root.sceneItems[i].id === root.cfg_scene) { currentIndex = i; break; }
            }
        }
        onActivated: root.cfg_scene = root.sceneItems[currentIndex].id
    }

    QQC2.CheckBox {
        id: liveSkyCheck
        Kirigami.FormData.label: "آسمان زنده (Live Sky):"
        text: "حرکت واقعی خورشید، رنگ آسمان و فاز دقیق ماه بر اساس ساعت محلی"
    }

    QQC2.SpinBox {
        id: latSpin
        Kirigami.FormData.label: "عرض جغرافیایی (°N):"
        from: -60
        to: 60
        stepSize: 1
        editable: true
    }

    QQC2.CheckBox {
        id: showBotCheck
        Kirigami.FormData.label: "همراه HUVI-BOT:"
        text: "پرواز و گشت‌زنی ربات HUVI-BOT در آسمان"
    }

    QQC2.CheckBox {
        id: showStarsCheck
        Kirigami.FormData.label: "آسمان شب:"
        text: "ستارگان چشمک‌زن، شهاب‌سنگ با کلیک و روشن شدن چراغ‌ها در شب"
    }

    QQC2.CheckBox {
        id: showRipplesCheck
        Kirigami.FormData.label: "موج آب:"
        text: "بازتاب نور و موج تعاملی روی آب با حرکت ماوس"
    }

    Kirigami.Separator {
        Kirigami.FormData.isSection: true
        Kirigami.FormData.label: "بیت شاهنامه روی دسکتاپ"
    }

    QQC2.CheckBox {
        id: showBeytCheck
        Kirigami.FormData.label: "نمایش بیت:"
        text: "نمایش بیت فردوسی (قابل جابه‌جایی با کشیدن ماوس و کلیک برای تغییر بیت)"
    }

    QQC2.ComboBox {
        id: posCombo
        enabled: showBeytCheck.checked
        Kirigami.FormData.label: "جایگاه بیت:"
        textRole: "label"
        model: root.posItems
        Component.onCompleted: {
            for (var i = 0; i < root.posItems.length; i++) {
                if (root.posItems[i].id === root.cfg_beytPosition) { currentIndex = i; break; }
            }
        }
        onActivated: root.cfg_beytPosition = root.posItems[currentIndex].id
    }

    RowLayout {
        Kirigami.FormData.label: "اندازهٔ کارت بیت:"
        enabled: showBeytCheck.checked
        QQC2.Slider {
            id: beytScaleSlider
            from: 0.75
            to: 1.55
            stepSize: 0.05
            Layout.preferredWidth: 180
        }
        QQC2.Label {
            text: Math.round(beytScaleSlider.value * 100) + "%"
        }
    }

    QQC2.Button {
        Kirigami.FormData.label: "بازنشانی:"
        enabled: showBeytCheck.checked
        text: "برگرداندن بیت به بالا-وسط"
        onClicked: {
            root.cfg_beytPosition = "top-center";
            root.cfg_beytX = 0.5;
            root.cfg_beytY = 0.13;
            posCombo.currentIndex = 0;
        }
    }

    Kirigami.Separator {
        Kirigami.FormData.isSection: true
        Kirigami.FormData.label: "کارایی"
    }

    QQC2.CheckBox {
        id: ecoModeCheck
        Kirigami.FormData.label: "حالت کم‌مصرف:"
        text: "Eco mode (انیمیشن آرام‌تر برای کاهش مصرف باتری)"
    }
}
