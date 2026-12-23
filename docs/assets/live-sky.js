/**
 * Huvaxstra Live Sky Engine — Zero-dependency real-time day/night sky
 * Features:
 *   - Real solar elevation & arc based on local clock and day-of-year (default lat: Tehran 35.69°N)
 *   - Smooth sky gradients: Deep Night -> Dawn -> Sunrise -> Day -> Golden Hour -> Sunset -> Dusk
 *   - Accurate synodic lunar phase (SVG crescent/quarter/gibbous/full) and real relative sky position
 *   - Twinkling stars (fade at sunrise), drifting pixel-soft clouds, dynamic lake shimmer reflection
 *   - Optional time-scrubber widget so visitors can preview any hour or stay on Live time
 */
(function () {
  const LAT_DEG = 35.6892; // Tehran default latitude (northern hemisphere)
  const SYNODIC_DAYS = 29.530588853;
  const NEW_MOON_EPOCH_MS = Date.UTC(2000, 0, 6, 18, 14, 0);

  function clamp(v, min, max) { return Math.max(min, Math.min(max, v)); }
  function lerp(a, b, t) { return a + (b - a) * t; }
  function lerpRgb(c1, c2, t) {
    return [
      Math.round(lerp(c1[0], c2[0], t)),
      Math.round(lerp(c1[1], c2[1], t)),
      Math.round(lerp(c1[2], c2[2], t)),
    ];
  }
  function rgb(c, a = 1) {
    return a >= 1 ? `rgb(${c[0]},${c[1]},${c[2]})` : `rgba(${c[0]},${c[1]},${c[2]},${a.toFixed(3)})`;
  }

  // Sky keyframes by solar elevation in degrees (-18 .. +90)
  const SKY_STOPS = [
    { el: -18, top: [6, 10, 22], mid: [12, 22, 42], bot: [22, 34, 58] },     // deep night
    { el: -8,  top: [11, 18, 38], mid: [34, 42, 72], bot: [106, 76, 98] },    // nautical twilight
    { el: -2,  top: [26, 40, 74], mid: [108, 86, 118], bot: [218, 134, 108] },// sunrise / sunset glow
    { el: 5,   top: [44, 86, 144], mid: [122, 148, 182], bot: [238, 182, 134] },// golden hour
    { el: 16,  top: [48, 114, 188], mid: [104, 166, 218], bot: [192, 220, 238] },// morning / afternoon
    { el: 48,  top: [32, 98, 178], mid: [78, 152, 216], bot: [168, 210, 240] }, // bright clear noon
  ];

  function sampleSky(elevDeg) {
    if (elevDeg <= SKY_STOPS[0].el) return SKY_STOPS[0];
    if (elevDeg >= SKY_STOPS[SKY_STOPS.length - 1].el) return SKY_STOPS[SKY_STOPS.length - 1];
    for (let i = 0; i < SKY_STOPS.length - 1; i++) {
      const a = SKY_STOPS[i], b = SKY_STOPS[i + 1];
      if (elevDeg >= a.el && elevDeg <= b.el) {
        const t = (elevDeg - a.el) / (b.el - a.el);
        return {
          top: lerpRgb(a.top, b.top, t),
          mid: lerpRgb(a.mid, b.mid, t),
          bot: lerpRgb(a.bot, b.bot, t),
        };
      }
    }
    return SKY_STOPS[0];
  }

  function dayOfYear(d) {
    const start = new Date(d.getFullYear(), 0, 0);
    return Math.floor((d - start) / 86400000);
  }

  // Solar elevation (deg) & normalized sky progress (-1 .. +1 around solar noon)
  function solarCoords(date, overrideHours) {
    const h = overrideHours !== null ? overrideHours : (date.getHours() + date.getMinutes() / 60 + date.getSeconds() / 3600);
    const doy = dayOfYear(date);
    const decl = 23.44 * Math.sin(((2 * Math.PI) / 365) * (doy - 81)) * Math.PI / 180;
    const lat = LAT_DEG * Math.PI / 180;
    const hourAngle = ((h - 12) * 15) * Math.PI / 180; // solar noon ≈ 12:00 local
    const sinEl = Math.sin(lat) * Math.sin(decl) + Math.cos(lat) * Math.cos(decl) * Math.cos(hourAngle);
    const elDeg = Math.asin(clamp(sinEl, -1, 1)) * 180 / Math.PI;
    // Horizontal position: sunrise east (left ~10%) -> noon center (50%) -> sunset west (right ~90%)
    const cosH0 = clamp(-Math.tan(lat) * Math.tan(decl), -0.99, 0.99);
    const dayHalfHours = (Math.acos(cosH0) * 180 / Math.PI) / 15;
    const sunrise = 12 - dayHalfHours;
    const sunset = 12 + dayHalfHours;
    const frac = (h - sunrise) / (sunset - sunrise); // 0 at sunrise, 0.5 noon, 1 at sunset
    return { elDeg, hour: h, sunrise, sunset, frac, decl, lat };
  }

  // Real lunar phase (0 = New, 0.25 = First Quarter, 0.5 = Full, 0.75 = Last Quarter)
  function moonInfo(date, sun) {
    const days = (date.getTime() - NEW_MOON_EPOCH_MS) / 86400000;
    const phase = ((days % SYNODIC_DAYS) + SYNODIC_DAYS) % SYNODIC_DAYS / SYNODIC_DAYS;
    const illum = 0.5 * (1 - Math.cos(phase * 2 * Math.PI)); // 0..1

    // Real approximate lunar hour angle lags behind the sun by phase * 24 hours
    const moonSolarHour = ((sun.hour - phase * 24) % 24 + 24) % 24;
    const ha = ((moonSolarHour - 12) * 15) * Math.PI / 180;
    const sinEl = Math.sin(sun.lat) * Math.sin(0) + Math.cos(sun.lat) * Math.cos(0) * Math.cos(ha);
    const elDeg = Math.asin(clamp(sinEl, -1, 1)) * 180 / Math.PI;
    const frac = (moonSolarHour - 6) / 12; // 0 = east horizon, 0.5 = high south, 1 = west horizon

    let nameFa = 'ماه نو';
    let nameEn = 'New Moon';
    if (phase < 0.03 || phase > 0.97) { nameFa = 'ماه نو'; nameEn = 'New Moon'; }
    else if (phase < 0.22) { nameFa = 'هلال فزاینده'; nameEn = 'Waxing Crescent'; }
    else if (phase < 0.28) { nameFa = 'تربیع اول'; nameEn = 'First Quarter'; }
    else if (phase < 0.47) { nameFa = 'کوژماه فزاینده'; nameEn = 'Waxing Gibbous'; }
    else if (phase < 0.53) { nameFa = 'بدر (ماه کامل)'; nameEn = 'Full Moon'; }
    else if (phase < 0.72) { nameFa = 'کوژماه کاهنده'; nameEn = 'Waning Gibbous'; }
    else if (phase < 0.78) { nameFa = 'تربیع دوم'; nameEn = 'Last Quarter'; }
    else { nameFa = 'هلال کاهنده'; nameEn = 'Waning Crescent'; }

    return { phase, illum, elDeg, frac, nameFa, nameEn };
  }

  // Generate exact illuminated lunar disc SVG path for given phase (0..1)
  function moonPhaseSvg(phase, size = 56) {
    const r = size / 2 - 4;
    const cx = size / 2, cy = size / 2;
    const angle = phase * 2 * Math.PI;
    const k = Math.cos(angle); // 1=new, 0=quarter, -1=full
    const rx = Math.abs(k) * r;
    const waxing = phase <= 0.5;
    // Outer lit semicircle sweep + inner terminator arc sweep
    let d;
    if (phase < 0.015 || phase > 0.985) {
      d = ''; // New moon (only subtle earthshine disc)
    } else if (Math.abs(phase - 0.5) < 0.015) {
      d = `M ${cx} ${cy - r} A ${r} ${r} 0 1 1 ${cx} ${cy + r} A ${r} ${r} 0 1 1 ${cx} ${cy - r} Z`;
    } else if (waxing) {
      // Right side lit
      const sweepInner = k > 0 ? 0 : 1;
      d = `M ${cx} ${cy - r} A ${r} ${r} 0 0 1 ${cx} ${cy + r} A ${rx.toFixed(2)} ${r} 0 0 ${sweepInner} ${cx} ${cy - r} Z`;
    } else {
      // Left side lit
      const sweepInner = k > 0 ? 1 : 0;
      d = `M ${cx} ${cy - r} A ${r} ${r} 0 0 0 ${cx} ${cy + r} A ${rx.toFixed(2)} ${r} 0 0 ${sweepInner} ${cx} ${cy - r} Z`;
    }
    return `
      <svg viewBox="0 0 ${size} ${size}" width="${size}" height="${size}" aria-hidden="true">
        <circle cx="${cx}" cy="${cy}" r="${r}" fill="rgba(18, 28, 48, 0.52)" stroke="rgba(190, 214, 240, 0.2)" stroke-width="1"/>
        ${d ? `<path d="${d}" fill="#f5efd9"/>` : ''}
        <circle cx="${cx - r * 0.28}" cy="${cy - r * 0.15}" r="${r * 0.12}" fill="rgba(120,130,150,0.12)"/>
        <circle cx="${cx + r * 0.18}" cy="${cy + r * 0.22}" r="${r * 0.18}" fill="rgba(120,130,150,0.10)"/>
      </svg>`;
  }

  function injectStyles() {
    if (document.getElementById('huvi-live-sky-css')) return;
    const style = document.createElement('style');
    style.id = 'huvi-live-sky-css';
    style.textContent = `
      .live-sky {
        position: fixed; inset: 0; z-index: -1; overflow: hidden; pointer-events: none;
        background: #070b16;
      }
      .sky-stars, .sky-clouds { position: absolute; inset: 0; }
      .sky-star {
        position: absolute; background: #f8f5e8; border-radius: 0;
        animation: skyTwinkle 3.4s steps(2, end) infinite;
      }
      @keyframes skyTwinkle {
        0%, 100% { opacity: 0.22; }
        50% { opacity: 0.96; }
      }
      .sky-sun {
        position: absolute; width: 64px; height: 64px; margin: -32px 0 0 -32px;
        border-radius: 50%;
        background: radial-gradient(circle, #fffdf0 0%, #ffe699 38%, rgba(255,180,92,0.5) 68%, rgba(255,140,70,0) 100%);
        box-shadow: 0 0 80px 26px rgba(255, 206, 120, 0.38);
        will-change: left, top, opacity;
      }
      .sky-moon {
        position: absolute; width: 58px; height: 58px; margin: -29px 0 0 -29px;
        filter: drop-shadow(0 0 18px rgba(215, 232, 255, 0.42));
        will-change: left, top, opacity;
      }
      .sky-cloud {
        position: absolute; height: 14px; border-radius: 2px;
        background: rgba(255, 250, 240, 0.14);
        box-shadow: 18px -6px 0 -1px rgba(255, 250, 240, 0.12), -14px -4px 0 -2px rgba(255, 250, 240, 0.10);
        animation: cloudDrift linear infinite;
      }
      @keyframes cloudDrift {
        from { transform: translateX(-160px); }
        to { transform: translateX(calc(100vw + 220px)); }
      }
      .sky-horizon {
        position: absolute; left: 0; right: 0; bottom: 0;
        width: 100%; height: 37vh; min-height: 220px; max-height: 410px;
        object-fit: cover; object-position: center bottom;
        pointer-events: none;
        filter: brightness(0.95);
        transition: filter 0.6s ease;
      }
      .sky-reflection {
        position: absolute; bottom: 0; height: 19vh; min-height: 100px; width: 170px;
        margin-left: -85px; pointer-events: none;
        background: radial-gradient(ellipse at top, rgba(255,214,132,0.42) 0%, rgba(111,214,232,0.16) 45%, rgba(0,0,0,0) 76%);
        filter: blur(2px);
        transition: opacity 0.5s ease;
      }
      .sky-shade {
        position: absolute; inset: 0; pointer-events: none;
        background: linear-gradient(180deg, rgba(6,10,22,0.12) 0%, rgba(6,10,22,0.22) 55%, rgba(6,10,22,0.42) 100%);
      }
      .sky-hud {
        position: fixed; bottom: 14px; left: 14px; z-index: 45;
        display: flex; align-items: center; gap: 8px;
        background: rgba(8, 13, 26, 0.78); backdrop-filter: blur(8px);
        border: 1px solid rgba(111, 214, 232, 0.35); border-radius: 999px;
        padding: 5px 12px; font-size: 11px; color: #e8f3ff;
        font-family: 'JetBrains Mono', ui-monospace, monospace;
        box-shadow: 0 6px 20px rgba(0,0,0,0.4);
      }
      .sky-hud input[type="range"] {
        width: 86px; accent-color: #ecc77e; cursor: pointer;
      }
      .sky-hud button {
        cursor: pointer; background: transparent; border: 1px solid #3c5985;
        color: #78e8b8; border-radius: 999px; padding: 2px 7px; font-size: 10px;
        font-family: inherit; font-weight: 700;
      }
      .sky-hud button.live { border-color: #78e8b8; background: rgba(120,232,184,0.14); }
      @media (max-width: 600px) {
        .sky-hud input[type="range"] { width: 58px; }
        .sky-hud .sky-moon-lbl { display: none; }
      }
    `;
    document.head.appendChild(style);
  }

  function init() {
    injectStyles();
    document.body.style.backgroundImage = 'none';
    document.body.style.backgroundColor = '#070b16';

    const root = document.createElement('div');
    root.className = 'live-sky';
    root.setAttribute('aria-hidden', 'true');
    root.innerHTML = `
      <div class="sky-stars"></div>
      <div class="sky-sun"></div>
      <div class="sky-moon"></div>
      <div class="sky-clouds"></div>
      <img class="sky-horizon" src="assets/horizon-layer.webp" alt="" />
      <div class="sky-reflection"></div>
      <div class="sky-shade"></div>
    `;
    document.body.prepend(root);

    // Build twinkling pixel stars in upper 62% of sky
    const starsBox = root.querySelector('.sky-stars');
    for (let i = 0; i < 65; i++) {
      const s = document.createElement('span');
      s.className = 'sky-star';
      const sz = i % 9 === 0 ? 3 : 2;
      s.style.width = sz + 'px';
      s.style.height = sz + 'px';
      s.style.left = ((i * 37.3 + 11) % 98.5).toFixed(2) + '%';
      s.style.top = ((i * 19.7 + 4) % 58).toFixed(2) + '%';
      s.style.animationDelay = ((i * 0.43) % 3.4).toFixed(2) + 's';
      s.style.background = i % 7 === 0 ? '#9be8ff' : (i % 11 === 0 ? '#f6d894' : '#f8f5e8');
      starsBox.appendChild(s);
    }

    // Build drifting atmospheric clouds
    const cloudsBox = root.querySelector('.sky-clouds');
    for (let i = 0; i < 5; i++) {
      const c = document.createElement('div');
      c.className = 'sky-cloud';
      c.style.width = (68 + i * 24) + 'px';
      c.style.top = (14 + i * 9) + '%';
      c.style.animationDuration = (62 + i * 19) + 's';
      c.style.animationDelay = (-i * 17) + 's';
      cloudsBox.appendChild(c);
    }

    const sunEl = root.querySelector('.sky-sun');
    const moonEl = root.querySelector('.sky-moon');
    const horizonEl = root.querySelector('.sky-horizon');
    const reflEl = root.querySelector('.sky-reflection');
    const shadeEl = root.querySelector('.sky-shade');

    // Compact live/preview time HUD pill
    const hud = document.createElement('div');
    hud.className = 'sky-hud';
    hud.dir = 'ltr';
    hud.innerHTML = `
      <span id="skyIcon">🌙</span>
      <span id="skyClock">--:--</span>
      <input id="skySlider" type="range" min="0" max="24" step="0.1" value="12" title="Preview time of day" />
      <button id="skyLiveBtn" class="live" type="button">LIVE</button>
      <span class="sky-moon-lbl" id="skyMoonLbl"></span>
    `;
    document.body.appendChild(hud);

    const clockEl = hud.querySelector('#skyClock');
    const iconEl = hud.querySelector('#skyIcon');
    const slider = hud.querySelector('#skySlider');
    const liveBtn = hud.querySelector('#skyLiveBtn');
    const moonLbl = hud.querySelector('#skyMoonLbl');

    let overrideHour = null;

    function update() {
      const now = new Date();
      const sun = solarCoords(now, overrideHour);
      const moon = moonInfo(now, sun);
      const sky = sampleSky(sun.elDeg);

      root.style.background = `linear-gradient(180deg, ${rgb(sky.top)} 0%, ${rgb(sky.mid)} 54%, ${rgb(sky.bot)} 100%)`;

      // Sun arc positioning (East left -> South center -> West right)
      const sunX = 10 + sun.frac * 80;
      const sunY = 74 - clamp((sun.elDeg + 6) / 72, 0, 1) * 62;
      const sunOp = clamp((sun.elDeg + 6) / 10, 0, 1);
      sunEl.style.left = `${sunX.toFixed(2)}%`;
      sunEl.style.top = `${sunY.toFixed(2)}%`;
      sunEl.style.opacity = sunOp.toFixed(3);
      // Warmer coral-amber sun near horizon, bright cream-gold high up
      const warmth = 1 - clamp((sun.elDeg - 2) / 22, 0, 1);
      sunEl.style.filter = `hue-rotate(${(-warmth * 16).toFixed(1)}deg) brightness(${(0.95 + sunOp * 0.1).toFixed(2)})`;

      // Moon real phase & relative sky arc
      moonEl.innerHTML = moonPhaseSvg(moon.phase, 56);
      const moonX = 10 + moon.frac * 80;
      const moonY = 74 - clamp((moon.elDeg + 5) / 68, 0, 1) * 60;
      const moonVisBase = clamp((moon.elDeg + 5) / 10, 0, 1);
      // Slightly fainter in bright midday sky, crisp at dusk/night
      const daylightFade = clamp((sun.elDeg - 5) / 25, 0, 1);
      const moonOp = moonVisBase * lerp(1, 0.34, daylightFade) * (0.28 + moon.illum * 0.72);
      moonEl.style.left = `${moonX.toFixed(2)}%`;
      moonEl.style.top = `${moonY.toFixed(2)}%`;
      moonEl.style.opacity = moonOp.toFixed(3);

      // Stars fade cleanly out as sun rises
      const starOp = clamp((-sun.elDeg + 2) / 14, 0, 1);
      starsBox.style.opacity = starOp.toFixed(3);

      // Clouds tint warm at golden hour, bright white in day, moody blue at night
      const cloudDay = clamp((sun.elDeg + 6) / 24, 0, 1);
      const cloudCol = lerpRgb([110, 130, 175], warmth > 0.35 && sun.elDeg > -6 ? [255, 200, 165] : [245, 250, 255], cloudDay);
      cloudsBox.querySelectorAll('.sky-cloud').forEach(c => {
        c.style.background = rgb(cloudCol, lerp(0.08, 0.34, cloudDay));
      });

      // Horizon silhouette adapts brightness smoothly between night, twilight, and noon
      const hBright = lerp(0.84, 1.18, cloudDay);
      const hSat = lerp(0.95, 1.12, cloudDay);
      horizonEl.style.filter = `brightness(${hBright.toFixed(2)}) saturate(${hSat.toFixed(2)})`;

      // Lake shimmer reflection tracks whichever bright body is higher
      if (sunOp > 0.25) {
        reflEl.style.left = `${clamp(sunX, 12, 88).toFixed(1)}%`;
        reflEl.style.background = `radial-gradient(ellipse at top, rgba(255,212,130,${(0.55 * sunOp).toFixed(2)}) 0%, rgba(255,165,105,${(0.22 * sunOp).toFixed(2)}) 45%, rgba(0,0,0,0) 76%)`;
        reflEl.style.opacity = '1';
      } else if (moonOp > 0.2) {
        reflEl.style.left = `${clamp(moonX, 12, 88).toFixed(1)}%`;
        reflEl.style.background = `radial-gradient(ellipse at top, rgba(165,222,255,${(0.45 * moonOp).toFixed(2)}) 0%, rgba(111,214,232,${(0.18 * moonOp).toFixed(2)}) 45%, rgba(0,0,0,0) 76%)`;
        reflEl.style.opacity = '1';
      } else {
        reflEl.style.opacity = '0';
      }

      // Soft contrast veil so text/cards remain readable during bright midday
      const shadeTop = lerp(0.08, 0.30, cloudDay);
      const shadeBot = lerp(0.32, 0.44, cloudDay);
      shadeEl.style.background = `linear-gradient(180deg, rgba(6,10,22,${shadeTop.toFixed(2)}) 0%, rgba(6,10,22,${(shadeTop + 0.10).toFixed(2)}) 55%, rgba(6,10,22,${shadeBot.toFixed(2)}) 100%)`;

      // HUD readout
      const hh = Math.floor(sun.hour) % 24;
      const mm = Math.floor((sun.hour - Math.floor(sun.hour)) * 60);
      clockEl.textContent = `${String(hh).padStart(2, '0')}:${String(mm).padStart(2, '0')}`;
      if (overrideHour === null) slider.value = sun.hour.toFixed(1);
      iconEl.textContent = sun.elDeg > 8 ? '☀️' : (sun.elDeg > -4 ? '🌅' : '🌙');
      const pct = Math.round(moon.illum * 100);
      moonLbl.textContent = `· ${moon.nameEn} ${pct}%`;
      hud.title = `Moon phase: ${moon.nameFa} (${pct}%)`;
    }

    slider.addEventListener('input', () => {
      overrideHour = parseFloat(slider.value);
      liveBtn.classList.remove('live');
      liveBtn.textContent = 'GO LIVE';
      update();
    });
    liveBtn.addEventListener('click', () => {
      overrideHour = null;
      liveBtn.classList.add('live');
      liveBtn.textContent = 'LIVE';
      update();
    });

    update();
    setInterval(update, 30000);
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
