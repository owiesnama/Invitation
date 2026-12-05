const T = {
  en: {
    and: "&",
    verseEn: "“And among His signs is that He created for you, from among yourselves, spouses so that you may find tranquility in them; and He placed between you affection and mercy.”",
    verseRef: "Surat Ar-Rum, 30:21",
    invite: "By the grace and generosity of Allah, and with hearts full of joy and gratitude, we are delighted to invite you to share the joy of the wedding of",
    occasion: "Wedding Celebration",
    dua: "Asking Allah to bless them, to bestow His blessings upon them, and to unite them in goodness, and to fill their days with affection, mercy and happiness.",
    presence: "Your presence completes our joy",
    playMusic: "Play music", pauseMusic: "Pause music", navWish: "Wishes", navMap: "Location", navMusic: "Music", navCal: "Save date",
    countdownTitle: "Counting down to the day", days: "Days", hours: "Hours", minutes: "Minutes", seconds: "Seconds",
    married: "Today we celebrate. Thank you for being part of our joy.",
    detailsTitle: "Wedding Details", ceremony: "Marriage Contract", celebration: "Wedding Celebration",
    directions: "Get directions", dress: "Dress code", rsvp: "RSVP",
    addCal: "Add to Google Calendar",
    wishesTitle: "Wishes for the Couple",
    wishesLede: "Leave a few kind words for the bride and groom. Wishes appear here once the couple has seen them.",
    yourName: "Your name", yourWish: "Your wish", send: "Send wish", update: "Update my wish",
    sending: "Sending…", sent: "Thank you! Your wish will appear once the couple approves it.",
    minePending: "Your wish is waiting for the couple's approval.",
    mineApproved: "Your wish is on the wall. If you edit it, it will need approval again.",
    mineRejected: "Your wish wasn't added to the wall.",
    needBoth: "Please add your name and a short message.",
    failed: "Your wish didn't save. Check your connection and try again.",
    tooMany: "Too many attempts. Please wait a minute and try again.",
    empty: "No wishes yet. Be the first to write one.",
    calTitle: (g, b) => `Wedding of ${g} & ${b}`
  },
  ar: {
    and: "و",
    verseEn: "", verseRef: "سورة الروم، الآية ٢١",
    invite: "بفضل الله وكرمه، وبقلوب يملؤها الفرح والامتنان، يسعدنا دعوتكم لمشاركتنا فرحة زفاف",
    occasion: "",
    dua: "سائلين الله أن يبارك لهما ويبارك عليهما ويجمع بينهما في خير، وأن يجعل أيامهما مودة ورحمة وسعادة.",
    presence: "حضوركم يكتمل به الفرح",
    playMusic: "تشغيل الموسيقى", pauseMusic: "إيقاف الموسيقى", navWish: "التهاني", navMap: "الموقع", navMusic: "موسيقى", navCal: "احفظ الموعد",
    countdownTitle: "العدّ التنازلي لليوم الموعود", days: "يوم", hours: "ساعة", minutes: "دقيقة", seconds: "ثانية",
    married: "اليوم نحتفل. شكراً لكونكم جزءاً من فرحتنا.",
    detailsTitle: "تفاصيل حفل الزفاف", ceremony: "عقد القران", celebration: "حفل الزفاف",
    directions: "الاتجاهات على الخريطة", dress: "الزي", rsvp: "تأكيد الحضور",
    addCal: "أضف إلى تقويم Google",
    wishesTitle: "تهاني للعروسين",
    wishesLede: "اترك كلمات طيبة للعريس والعروس. تظهر التهاني هنا بعد اطلاع العروسين عليها.",
    yourName: "اسمك", yourWish: "تهنئتك", send: "أرسل التهنئة", update: "حدّث تهنئتي",
    sending: "جارٍ الإرسال…", sent: "شكراً لك! ستظهر تهنئتك بعد موافقة العروسين.",
    minePending: "تهنئتك بانتظار موافقة العروسين.",
    mineApproved: "تهنئتك معروضة على الجدار. إذا عدّلتها ستحتاج إلى موافقة جديدة.",
    mineRejected: "لم تُضف تهنئتك إلى الجدار.",
    needBoth: "يرجى كتابة اسمك ورسالة قصيرة.",
    failed: "لم تُحفظ التهنئة. تحقق من الاتصال وحاول مجدداً.",
    tooMany: "محاولات كثيرة. انتظر دقيقة ثم حاول مجدداً.",
    empty: "لا توجد تهانٍ بعد. كن أول من يكتب.",
    calTitle: (g, b) => `زفاف ${g} و${b}`
  }
};

let lang = "ar";
try { const s = localStorage.getItem("wedding-lang"); if (s === "ar" || s === "en") lang = s; } catch (e) {}

const $ = (id) => document.getElementById(id);
const t = (k) => T[lang][k];
const target = new Date(CONFIG.date);
const locale = () => lang === "ar" ? "ar-SD-u-ca-gregory" : "en-GB";

function fmt(opts) {
  return new Intl.DateTimeFormat(locale(), { timeZone: CONFIG.timeZone, ...opts }).format(target);
}
function fmtTime(hhmm) {
  const [h, m] = hhmm.split(":").map(Number);
  const d = new Date(Date.UTC(2000, 0, 1, h, m));
  return new Intl.DateTimeFormat(locale(), { hour: "numeric", minute: "2-digit", hour12: true, timeZone: "UTC" }).format(d);
}

function renderStatic() {
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  document.querySelectorAll(".lang button").forEach(b => b.setAttribute("aria-pressed", String(b.dataset.l === lang)));
  document.querySelectorAll("[data-i18n]").forEach(el => { const v = t(el.dataset.i18n); if (typeof v === "string") el.textContent = v; });
  $("verse-en").hidden = !t("verseEn");
  document.querySelector(".occasion").hidden = !t("occasion");
  $("fam-groom").textContent = CONFIG.groomFamily[lang];
  $("fam-bride").textContent = CONFIG.brideFamily[lang];
  $("groom").textContent = CONFIG.groom[lang];
  $("bride").textContent = CONFIG.bride[lang];
  $("foot-names").textContent = `${CONFIG.groom[lang]} ${t("and")} ${CONFIG.bride[lang]}`;
  $("ds-weekday").textContent = fmt({ weekday: "long" });
  $("ds-day").textContent = fmt({ day: "numeric" });
  $("ds-monthyear").textContent = fmt({ month: "long", year: "numeric" });

  const ev = $("events"); ev.textContent = "";
  for (const e of CONFIG.events) {
    const box = document.createElement("div"); box.className = "event";
    const h = document.createElement("h3"); h.textContent = t(e.key);
    const w = document.createElement("div"); w.className = "when"; w.textContent = `${fmtTime(e.start)} – ${fmtTime(e.end)}`;
    const p1 = document.createElement("div"); p1.className = "place"; p1.textContent = e.place[lang];
    const p2 = document.createElement("p"); p2.textContent = e.address[lang];
    const a = document.createElement("a"); a.href = e.map; a.target = "_blank"; a.rel = "noopener"; a.textContent = t("directions") + (lang === "ar" ? " ←" : " →");
    box.append(h, w, p1, p2, a); ev.append(box);
  }
  const n = $("notes"); n.textContent = "";
  const noteList = [["dress", CONFIG.dressCode], ["rsvp", CONFIG.rsvpBy]].filter(([, v]) => v);
  n.hidden = !noteList.length;
  for (const [k, v] of noteList) {
    const s = document.createElement("span"); const st = document.createElement("strong");
    st.textContent = t(k) + ": "; s.append(st, v[lang]); n.append(s);
  }
  const first = CONFIG.events[0], last = CONFIG.events[CONFIG.events.length - 1];
  const dayStr = CONFIG.date.slice(0, 10), off = CONFIG.date.slice(19);
  const iso = (hhmm) => new Date(`${dayStr}T${hhmm}:00${off}`).toISOString().replace(/[-:]|\.\d{3}/g, "");
  const params = new URLSearchParams({
    action: "TEMPLATE",
    text: t("calTitle")(CONFIG.groom[lang], CONFIG.bride[lang]),
    dates: `${iso(first.start)}/${iso(last.end)}`,
    location: `${first.place[lang]}, ${first.address[lang]}`,
    details: `${t("invite")} ${CONFIG.groom[lang]} ${t("and")} ${CONFIG.bride[lang]}`
  });
  $("gcal").href = "https://calendar.google.com/calendar/render?" + params.toString();
  $("w-submit").textContent = myWish ? t("update") : t("send");
  $("nav-cal").href = $("gcal").href; $("nav-map").href = first.map;
  setMusicUI();
  renderWall(); renderMine();
}

function tick() {
  const ms = target - Date.now();
  if (ms <= 0) { $("countdown").hidden = true; $("cd-done").hidden = false; return; }
  const s = Math.floor(ms / 1000);
  const nf = new Intl.NumberFormat(lang === "ar" ? "ar-SD" : "en-GB", { minimumIntegerDigits: 2, useGrouping: false });
  $("cd-d").textContent = nf.format(Math.floor(s / 86400));
  $("cd-h").textContent = nf.format(Math.floor(s / 3600) % 24);
  $("cd-m").textContent = nf.format(Math.floor(s / 60) % 60);
  const sEl = $("cd-s"); sEl.textContent = nf.format(s % 60);
  sEl.classList.remove("tick"); void sEl.offsetWidth; sEl.classList.add("tick");
}

document.querySelectorAll(".lang button").forEach(b => b.addEventListener("click", () => {
  lang = b.dataset.l;
  try { localStorage.setItem("wedding-lang", lang); } catch (e) {}
  renderStatic(); tick();
}));

/* ---------------- Wishes wall ----------------
   Approved wishes and the guest's own wish are rendered into the page by the server (window.WISHES, window.MY_WISH).
   A new or edited wish is posted to /wishes and waits for approval in the admin panel. */
const wishes = Array.isArray(window.WISHES) ? window.WISHES : [];
let myWish = window.MY_WISH || null;

function renderMine() {
  const el = $("mine");
  if (!myWish) { el.hidden = true; return; }
  const st = myWish.status;
  el.hidden = false;
  el.className = "mine" + (st === "approved" ? " approved" : "");
  el.textContent = st === "approved" ? t("mineApproved") : st === "rejected" ? t("mineRejected") : t("minePending");
}

function renderWall() {
  const wall = $("wall"); wall.textContent = "";
  if (!wishes.length) {
    const d = document.createElement("div"); d.className = "empty"; d.textContent = t("empty");
    wall.append(d); return;
  }
  const dtf = new Intl.DateTimeFormat(locale(), { day: "numeric", month: "short", timeZone: CONFIG.timeZone });
  for (const w of wishes) {
    const art = document.createElement("article"); art.className = "wish";
    const p = document.createElement("p"); p.textContent = w.message;
    const f = document.createElement("footer");
    const who = document.createElement("span"); const b = document.createElement("b");
    b.textContent = w.name; who.append("— ", b);
    const right = document.createElement("span");
    if (w.created_at) right.append(dtf.format(new Date(w.created_at)));
    f.append(who, right); art.append(p, f); wall.append(art);
  }
}

function fillForm() {
  if (!myWish) return;
  $("w-name").value = myWish.name; $("w-msg").value = myWish.message;
  $("w-count").textContent = `${myWish.message.length} / 600`;
}

$("w-msg").addEventListener("input", (e) => { $("w-count").textContent = `${e.target.value.length} / 600`; });

$("wish-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const status = $("w-status");
  const name = $("w-name").value.trim(), message = $("w-msg").value.trim();
  if (!name || !message) { status.textContent = t("needBoth"); return; }
  const btn = $("w-submit"); btn.disabled = true; status.textContent = t("sending");
  try {
    const res = await fetch("/wishes", {
      method: "POST",
      credentials: "same-origin",
      headers: {
        "Content-Type": "application/json", "Accept": "application/json",
        "X-CSRF-TOKEN": document.querySelector('meta[name="csrf-token"]').content
      },
      body: JSON.stringify({ name, message })
    });
    if (res.ok) {
      const saved = await res.json();
      myWish = { name, message, status: saved.status };
      status.textContent = t("sent");
      btn.textContent = t("update");
      renderMine();
    } else {
      status.textContent = res.status === 422 ? t("needBoth") : res.status === 429 ? t("tooMany") : t("failed");
    }
  } catch (err) {
    status.textContent = t("failed");
  } finally { btn.disabled = false; }
});

/* ---------------- Music: an original, gently plucked piece generated live (D Nahawand, ~66 BPM) ---------------- */
const Music = (() => {
  let ctx = null, master, bus, timer = null, suspendT = null, bar = 0, nextTime = 0;
  const beat = 60 / 66;
  const hz = (m) => 440 * Math.pow(2, (m - 69) / 12);
  const chords = [[50,53,57],[46,50,53],[43,46,50],[45,49,52]];       // Dm  Bb  Gm  A
  const MEL = [
    [[0,74],[1.5,76],[2,77],[3,76]],   [[0,74],[2,70],[3,74]],
    [[0,70],[1,74],[2,79],[3,77]],     [[0,76],[1,73],[2,76],[3.5,73]],
    [[0,69],[1,74],[2,77],[3,81]],     [[0,82],[1,81],[2,77],[3,74]],
    [[0,79],[1,77],[2,76],[3,74]],     [[0,73],[2,76],[3,69]]
  ];
  function setup() {
    const AC = window.AudioContext || window.webkitAudioContext;
    if (!AC) return false;
    ctx = new AC();
    master = ctx.createGain(); master.gain.value = 0;
    bus = ctx.createGain();
    const comp = ctx.createDynamicsCompressor();
    const len = Math.floor(ctx.sampleRate * 3.2), ir = ctx.createBuffer(2, len, ctx.sampleRate);
    for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / len, 2.6); }
    const verb = ctx.createConvolver(); verb.buffer = ir;
    const wet = ctx.createGain(); wet.gain.value = .5;
    const dry = ctx.createGain(); dry.gain.value = .75;
    const dl = ctx.createDelay(1.5); dl.delayTime.value = beat * .75;
    const fb = ctx.createGain(); fb.gain.value = .28;
    const dlw = ctx.createGain(); dlw.gain.value = .22;
    bus.connect(dry); bus.connect(verb); verb.connect(wet);
    bus.connect(dl); dl.connect(fb); fb.connect(dl); dl.connect(dlw);
    dry.connect(master); wet.connect(master); dlw.connect(master);
    master.connect(comp); comp.connect(ctx.destination);
    return true;
  }
  function pluck(m, t, vel, dur) {
    const o = ctx.createOscillator(), o2 = ctx.createOscillator(), g = ctx.createGain(), g2 = ctx.createGain(), f = ctx.createBiquadFilter();
    o.type = "triangle"; o.frequency.value = hz(m);
    o2.type = "sine"; o2.frequency.value = hz(m) * 2.002; g2.gain.value = .3;
    f.type = "lowpass"; f.frequency.setValueAtTime(3400, t); f.frequency.exponentialRampToValueAtTime(500, t + dur);
    g.gain.setValueAtTime(0.0001, t); g.gain.linearRampToValueAtTime(vel, t + .01); g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    o.connect(f); o2.connect(g2); g2.connect(f); f.connect(g); g.connect(bus);
    o.start(t); o2.start(t); o.stop(t + dur + .05); o2.stop(t + dur + .05);
  }
  function pad(notes, t, dur) {
    for (const m of notes) for (const det of [-7, 7]) {
      const o = ctx.createOscillator(), g = ctx.createGain(), f = ctx.createBiquadFilter();
      o.type = "sawtooth"; o.frequency.value = hz(m); o.detune.value = det;
      f.type = "lowpass"; f.frequency.value = 650;
      g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(.018, t + dur * .45); g.gain.linearRampToValueAtTime(0, t + dur + .8);
      o.connect(f); f.connect(g); g.connect(bus); o.start(t); o.stop(t + dur + .9);
    }
  }
  function scheduleBar(i, t) {
    const ch = chords[i % 4], round = Math.floor(i / 8);
    pad(ch, t, beat * 4);
    pluck(ch[0] - 12, t, .28, beat * 4);
    const arp = [ch[0] + 12, ch[1] + 12, ch[2] + 12, ch[1] + 12];
    for (let k = 0; k < 8; k++) pluck(arp[k % 4], t + k * beat / 2, k % 2 ? .07 : .1, 1.5);
    if (i >= 4) for (const [b, m] of MEL[i % 8]) pluck(m + (round % 2 && b === 0 ? 0 : 0), t + b * beat, .2, 2.8);
  }
  function loop() {
    while (nextTime < ctx.currentTime + .8) { scheduleBar(bar++, nextTime); nextTime += beat * 4; }
  }
  return {
    playing: false,
    async play() {
      if (!ctx && !setup()) return false;
      clearTimeout(suspendT);
      try { await ctx.resume(); } catch (e) { return false; }
      if (!timer) { nextTime = ctx.currentTime + .1; timer = setInterval(loop, 120); loop(); }
      master.gain.cancelScheduledValues(ctx.currentTime);
      master.gain.setValueAtTime(master.gain.value, ctx.currentTime);
      master.gain.linearRampToValueAtTime(.9, ctx.currentTime + 2.5);
      this.playing = true; return true;
    },
    pause() {
      if (!ctx) return;
      master.gain.cancelScheduledValues(ctx.currentTime);
      master.gain.setValueAtTime(master.gain.value, ctx.currentTime);
      master.gain.linearRampToValueAtTime(0, ctx.currentTime + 1);
      this.playing = false;
      suspendT = setTimeout(() => { clearInterval(timer); timer = null; ctx.suspend(); }, 1200);
    }
  };
})();

function setMusicUI() {
  const on = Music.playing;
  $("music-pill").setAttribute("aria-pressed", String(on));
  $("nav-music").setAttribute("aria-pressed", String(on));
  $("music-pill-label").textContent = on ? t("pauseMusic") : t("playMusic");
}
async function toggleMusic() {
  if (Music.playing) Music.pause(); else await Music.play();
  setMusicUI();
}
$("music-pill").addEventListener("click", toggleMusic);
$("nav-music").addEventListener("click", toggleMusic);
$("nav-wish").addEventListener("click", () => $("wishes").scrollIntoView({ behavior: "smooth", block: "start" }));
document.addEventListener("visibilitychange", () => { if (document.hidden && Music.playing) { Music.pause(); setMusicUI(); } });

/* ---------------- Gold dust + scroll reveals ---------------- */
const reduceMotion = window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
(function dust() {
  const c = $("dust"), g = c.getContext && c.getContext("2d");
  if (!g || reduceMotion) return;
  let W, H, dpr, motes = [];
  function size() {
    dpr = Math.min(2, window.devicePixelRatio || 1);
    W = innerWidth; H = innerHeight; c.width = W * dpr; c.height = H * dpr; g.setTransform(dpr, 0, 0, dpr, 0, 0);
  }
  size(); addEventListener("resize", size);
  for (let i = 0; i < 42; i++) motes.push({ x: Math.random() * W, y: Math.random() * H, r: .6 + Math.random() * 1.8, v: .12 + Math.random() * .35, p: Math.random() * 6.28, d: (Math.random() - .5) * .25 });
  (function frame() {
    g.clearRect(0, 0, W, H);
    for (const m of motes) {
      m.y -= m.v; m.x += m.d + Math.sin(m.p) * .15; m.p += .02;
      if (m.y < -8) { m.y = H + 8; m.x = Math.random() * W; }
      const a = .25 + .35 * (0.5 + 0.5 * Math.sin(m.p * 2));
      g.beginPath(); g.fillStyle = `rgba(201,160,72,${a})`; g.arc(m.x, m.y, m.r, 0, 6.283); g.fill();
    }
    requestAnimationFrame(frame);
  })();
})();
(function reveals() {
  if (reduceMotion || !("IntersectionObserver" in window)) return;
  const io = new IntersectionObserver((es) => es.forEach((e) => {
    if (e.isIntersecting) { e.target.classList.remove("pre"); io.unobserve(e.target); }
  }), { threshold: .12 });
  document.querySelectorAll(".reveal").forEach((el) => {
    if (el.getBoundingClientRect().top > innerHeight * .9) { el.classList.add("pre"); io.observe(el); }
  });
})();

renderStatic(); tick(); setInterval(tick, 1000);
fillForm();
