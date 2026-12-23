var allDesktops = desktops();
for (var i = 0; i < allDesktops.length; i++) {
    var d = allDesktops[i];
    d.wallpaperPlugin = "org.huvax.alive";
    d.currentConfigGroup = Array("Wallpaper", "org.huvax.alive", "General");
    d.writeConfig("liveSky", true);
    d.writeConfig("showBot", true);
    d.writeConfig("showStars", true);
    d.writeConfig("showRipples", true);
    d.writeConfig("ecoMode", false);
}
