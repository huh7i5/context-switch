(() => {
  const SOURCE_LABELS = {
    antigravity: "Antigravity",
    claude: "Claude Code",
    codex: "Codex",
    git: "Git",
    webhook: "Hook",
  };

  const SOURCE_ICONS = {
    claude:
      '<svg class="src-ico" width="12" height="12" viewBox="0 0 24 24" aria-hidden="true">' +
      '<path fill="currentColor" d="m4.7144 15.9555 4.7174-2.6471.079-.2307-.079-.1275h-.2307l-.7893-.0486-2.6956-.0729-2.3375-.0971-2.2646-.1214-.5707-.1215-.5343-.7042.0546-.3522.4797-.3218.686.0608 1.5179.1032 2.2767.1578 1.6514.0972 2.4468.255h.3886l.0546-.1579-.1336-.0971-.1032-.0972L6.973 9.8356l-2.55-1.6879-1.3356-.9714-.7225-.4918-.3643-.4614-.1578-1.0078.6557-.7225.8803.0607.2246.0607.8925.686 1.9064 1.4754 2.4893 1.8336.3643.3035.1457-.1032.0182-.0728-.164-.2733-1.3539-2.4467-1.445-2.4893-.6435-1.032-.17-.6194c-.0607-.255-.1032-.4674-.1032-.7285L6.287.1335 6.6997 0l.9957.1336.419.3642.6192 1.4147 1.0018 2.2282 1.5543 3.0296.4553.8985.2429.8318.091.255h.1579v-.1457l.1275-1.706.2368-2.0947.2307-2.6957.0789-.7589.3764-.9107.7468-.4918.5828.2793.4797.686-.0668.4433-.2853 1.8517-.5586 2.9021-.3643 1.9429h.2125l.2429-.2429.9835-1.3053 1.6514-2.0643.7286-.8196.85-.9046.5464-.4311h1.0321l.759 1.1293-.34 1.1657-1.0625 1.3478-.8804 1.1414-1.2628 1.7-.7893 1.36.0729.1093.1882-.0183 2.8535-.607 1.5421-.2794 1.8396-.3157.8318.3886.091.3946-.3278.8075-1.967.4857-2.3072.4614-3.4364.8136-.0425.0304.0486.0607 1.5482.1457.6618.0364h1.621l3.0175.2247.7892.522.4736.6376-.079.4857-1.2142.6193-1.6393-.3886-3.825-.9107-1.3113-.3279h-.1822v.1093l1.0929 1.0686 2.0035 1.8092 2.5075 2.3314.1275.5768-.3218.4554-.34-.0486-2.2039-1.6575-.85-.7468-1.9246-1.621h-.1275v.17l.4432.6496 2.3436 3.5214.1214 1.0807-.17.3521-.6071.2125-.6679-.1214-1.3721-1.9246L14.38 17.959l-1.1414-1.9428-.1397.079-.674 7.2552-.3156.3703-.7286.2793-.6071-.4614-.3218-.7468.3218-1.4753.3886-1.9246.3157-1.53.2853-1.9004.17-.6314-.0121-.0425-.1397.0182-1.4328 1.9672-2.1796 2.9446-1.7243 1.8456-.4128.164-.7164-.3704.0667-.6618.4008-.5889 2.386-3.0357 1.4389-1.882.929-1.0868-.0062-.1579h-.0546l-6.3385 4.1164-1.1293.1457-.4857-.4554.0608-.7467.2307-.2429 1.9064-1.3114Z"/>' +
      "</svg>",
    codex:
      '<svg class="src-ico" width="12" height="12" viewBox="0 0 24 24" aria-hidden="true">' +
      '<path fill="currentColor" d="M22.2819 9.8211a5.9847 5.9847 0 0 0-.5157-4.9108 6.0462 6.0462 0 0 0-6.5098-2.9A6.0651 6.0651 0 0 0 4.9807 4.1818a5.9847 5.9847 0 0 0-3.9977 2.9 6.0462 6.0462 0 0 0 .7427 7.0966 5.98 5.98 0 0 0 .511 4.9107 6.051 6.051 0 0 0 6.5146 2.9001A5.9847 5.9847 0 0 0 13.2599 24a6.0557 6.0557 0 0 0 5.7718-4.2058 5.9894 5.9894 0 0 0 3.9977-2.9001 6.0557 6.0557 0 0 0-.7475-7.0729zm-9.022 12.6081a4.4755 4.4755 0 0 1-2.8764-1.0408l.1419-.0804 4.7783-2.7582a.7948.7948 0 0 0 .3927-.6813v-6.7369l2.02 1.1686a.071.071 0 0 1 .038.052v5.5826a4.504 4.504 0 0 1-4.4945 4.4944zm-9.6607-4.1254a4.4708 4.4708 0 0 1-.5346-3.0137l.142.0852 4.783 2.7582a.7712.7712 0 0 0 .7806 0l5.8428-3.3685v2.3324a.0804.0804 0 0 1-.0332.0615L9.74 19.9502a4.4992 4.4992 0 0 1-6.1408-1.6464zM2.3408 7.8956a4.485 4.485 0 0 1 2.3655-1.9728V11.6a.7664.7664 0 0 0 .3879.6765l5.8144 3.3543-2.0201 1.1685a.0757.0757 0 0 1-.071 0l-4.8303-2.7865A4.504 4.504 0 0 1 2.3408 7.872zm16.5963 3.8558L13.1038 8.364 15.1192 7.2a.0757.0757 0 0 1 .071 0l4.8303 2.7913a4.4944 4.4944 0 0 1-.6765 8.1042v-5.6772a.79.79 0 0 0-.407-.667zm2.0107-3.0231l-.142-.0852-4.7735-2.7818a.7759.7759 0 0 0-.7854 0L9.409 9.2297V6.8974a.0662.0662 0 0 1 .0284-.0615l4.8303-2.7866a4.4992 4.4992 0 0 1 6.6802 4.66zM8.3065 12.863l-2.02-1.1638a.0804.0804 0 0 1-.038-.0567V6.0742a4.4992 4.4992 0 0 1 7.3757-3.4537l-.142.0805L8.704 5.459a.7948.7948 0 0 0-.3927.6813zm1.0976-2.3654l2.602-1.4998 2.6069 1.4998v2.9994l-2.5974 1.4997-2.6067-1.4997Z"/>' +
      "</svg>",
    git:
      '<svg class="src-ico" width="12" height="12" viewBox="0 0 24 24" aria-hidden="true">' +
      '<path fill="currentColor" d="M13.09 23.549a1.54 1.54 0 0 1-2.18 0L.451 13.089a1.54 1.54 0 0 1 0-2.179l7.191-7.19 2.733 2.733a1.85 1.85 0 0 0 .964 2.326v6.66a1.849 1.849 0 1 0 1.54 0V8.957l2.508 2.508a1.85 1.85 0 1 0 1.09-1.09l-2.634-2.634a1.85 1.85 0 0 0-2.378-2.377L8.73 2.63 10.91.451a1.54 1.54 0 0 1 2.179 0l10.459 10.46a1.54 1.54 0 0 1 0 2.179z"/>' +
      "</svg>",
    webhook:
      '<svg class="src-ico" width="12" height="12" viewBox="0 0 24 24" aria-hidden="true">' +
      '<path fill="currentColor" d="M13.6 2.2 4.8 13.2h6.1l-1.3 8.6 9.6-11.2h-6.1l.5-8.4z"/>' +
      "</svg>",
  };

  const ICON_SOUND_ON =
    '<svg width="15" height="15" viewBox="0 0 20 20" fill="none" aria-hidden="true">' +
    '<path d="M3.5 8.2h2.8L10.5 4.8v10.4L6.3 11.8H3.5a.8.8 0 0 1-.8-.8V9a.8.8 0 0 1 .8-.8Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>' +
    '<path d="M13.5 7.4a4 4 0 0 1 0 5.2M15.7 5.4a6.8 6.8 0 0 1 0 9.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>' +
    "</svg>";

  const ICON_SOUND_OFF =
    '<svg width="15" height="15" viewBox="0 0 20 20" fill="none" aria-hidden="true">' +
    '<path d="M3.5 8.2h2.8L10.5 4.8v10.4L6.3 11.8H3.5a.8.8 0 0 1-.8-.8V9a.8.8 0 0 1 .8-.8Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>' +
    '<path d="M13.8 8.2l3.6 3.6m0-3.6-3.6 3.6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>' +
    "</svg>";

  const ICON_SUN =
    '<svg width="15" height="15" viewBox="0 0 20 20" fill="none" aria-hidden="true">' +
    '<circle cx="10" cy="10" r="3.4" stroke="currentColor" stroke-width="1.5"/>' +
    '<path d="M10 2.8v1.7M10 15.5v1.7M2.8 10h1.7M15.5 10h1.7M4.9 4.9l1.2 1.2M13.9 13.9l1.2 1.2M15.1 4.9l-1.2 1.2M6.1 13.9l-1.2 1.2" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>' +
    "</svg>";

  const ICON_MOON =
    '<svg width="15" height="15" viewBox="0 0 20 20" fill="none" aria-hidden="true">' +
    '<path d="M15.6 12.6A6.3 6.3 0 0 1 7.4 4.4a6.5 6.5 0 1 0 8.2 8.2Z" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>' +
    "</svg>";

  const ICON_CLOSE =
    '<svg width="11" height="11" viewBox="0 0 16 16" fill="none" aria-hidden="true">' +
    '<path d="M4.5 4.5l7 7m0-7-7 7" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/>' +
    "</svg>";

  const I18N = {
    en: {
      pillRun: "Running",
      pillWait: "Waiting",
      pillIdle: "Idle",
      tabAll: "All",
      tabWait: "Waiting",
      tabRun: "Running",
      tabPin: "Pinned",
      sourceAll: "All Sources",
      sourceHook: "Hook",
      ackAll: "Ack All",
      ackAllTitle: "Acknowledge all waiting sessions",
      addRepo: "+ Repo",
      addRepoTitle: "Watch a local Git repository",
      soundTitleOn: "Sound alerts: ON",
      soundTitleOff: "Sound alerts: OFF",
      prefsTitle: "Preferences",
      themeToLight: "Switch to Light appearance",
      themeToDark: "Switch to Dark appearance",
      prefStale: "Stale alert (min)",
      prefToast: "Desktop alerts",
      prefSubagents: "Subagents",
      prefHidden: "Show hidden",
      prefOpacity: "Opacity",
      prefLang: "Language",
      repoPlaceholder: "Local repository folder path (e.g. D:\\my-project)",
      repoWatch: "Watch",
      repoCancel: "Cancel",
      unwatchRepo: "Unwatch repository",
      emptyCards: "All clear. No matching active contexts.",
      dblRename: "Double-click to rename",
      promptRename: "Rename context:",
      ack: "Ack",
      notePlaceholder: "Next step / parking note (Enter to save)...",
      overdueSuffix: "m+",
      pinnedTag: "Pinned",
      pin: "Pin",
      unpin: "Unpin",
      note: "Note",
      copy: "Copy",
      copiedBanner: (t) => `Copied handoff summary: ${t}`,
      open: "Open",
      hide: "Hide",
      show: "Show",
      titleWait: (n) => `(${n} Waiting) ContextSwitch`,
      titleClear: "ContextSwitch",
    },
    "zh-CN": {
      pillRun: "运行",
      pillWait: "等待",
      pillIdle: "空闲",
      tabAll: "全部",
      tabWait: "等待",
      tabRun: "运行",
      tabPin: "置顶",
      sourceAll: "全部来源",
      sourceHook: "Hook",
      ackAll: "全部确认",
      ackAllTitle: "确认所有等待中的会话",
      addRepo: "+ 仓库",
      addRepoTitle: "监控本地 Git 仓库",
      soundTitleOn: "提示音：开启",
      soundTitleOff: "提示音：关闭",
      prefsTitle: "偏好设置",
      themeToLight: "切换浅色外观",
      themeToDark: "切换深色外观",
      prefStale: "超时提醒 (分钟)",
      prefToast: "桌面通知",
      prefSubagents: "显示子代理",
      prefHidden: "显示已隐藏",
      prefOpacity: "透明度",
      prefLang: "语言",
      repoPlaceholder: "本地仓库目录路径 (例如 D:\\my-project)",
      repoWatch: "开始监控",
      repoCancel: "取消",
      unwatchRepo: "取消监控该仓库",
      emptyCards: "当前无匹配的活动会话。",
      dblRename: "双击重命名",
      promptRename: "重命名会话：",
      ack: "确认",
      notePlaceholder: "下一步备注（按 Enter 保存）...",
      overdueSuffix: "分+",
      pinnedTag: "已置顶",
      pin: "置顶",
      unpin: "取消置顶",
      note: "备注",
      copy: "复制",
      copiedBanner: (t) => `已复制交接摘要：${t}`,
      open: "打开",
      hide: "隐藏",
      show: "显示",
      titleWait: (n) => `(${n} 等待中) ContextSwitch`,
      titleClear: "ContextSwitch",
    },
  };

  let snapshot = {
    sessions: [],
    counts: { running: 0, waiting: 0, idle: 0, error: 0, overdue: 0, total: 0 },
    settings: { sound: true, toast: true, stale_minutes: 15, show_subagents: false, opacity: 100, language: "en" },
    watched_repos: [],
    server_time: Date.now() / 1000,
  };

  let statusFilter = "all";
  let sourceFilter = "all";
  let showHidden = false;
  let draggingOpacity = false;
  let openNotes = new Set();
  let audioCtx = null;

  const $ = (id) => document.getElementById(id);

  function normalizeLanguage(raw) {
    const v = String(raw || "").trim().toLowerCase();
    if (v === "zh" || v === "zh-cn" || v === "zh_cn" || v === "zh-hans" || raw === "简体中文") {
      return "zh-CN";
    }
    return "en";
  }

  function normalizeOpacity(raw) {
    const n = Number(raw);
    if (!Number.isFinite(n)) return 100;
    return Math.min(100, Math.max(45, Math.round(n)));
  }

  function currentLanguage() {
    return normalizeLanguage(snapshot.settings && snapshot.settings.language);
  }

  function strings() {
    return I18N[currentLanguage()] || I18N.en;
  }

  function applyOpacityUi(opacityPct) {
    const op = normalizeOpacity(opacityPct);
    document.documentElement.style.setProperty("--glass-opacity", (op / 100).toFixed(2));
    const slider = $("pref-opacity");
    const val = $("pref-opacity-val");
    if (slider) slider.value = String(op);
    if (val) val.textContent = `${op}%`;
  }

  function applyLanguageTexts() {
    const lang = currentLanguage();
    const tr = strings();
    document.documentElement.setAttribute("lang", lang === "zh-CN" ? "zh-CN" : "en");

    const setTxt = (selector, value) => {
      const el = document.querySelector(selector);
      if (el) el.textContent = value;
    };
    setTxt('.ftab[data-filter="all"]', tr.tabAll);
    setTxt('.ftab[data-filter="waiting"] span:first-child', tr.tabWait);
    setTxt('.ftab[data-filter="running"]', tr.tabRun);
    setTxt('.ftab[data-filter="pinned"]', tr.tabPin);
    setTxt('#source-filter option[value="all"]', tr.sourceAll);
    setTxt('#source-filter option[value="webhook"]', tr.sourceHook);

    const ackAll = $("btn-ack-all");
    if (ackAll) {
      ackAll.textContent = tr.ackAll;
      ackAll.title = tr.ackAllTitle;
    }
    const addRepo = $("btn-add-repo");
    if (addRepo) {
      addRepo.textContent = tr.addRepo;
      addRepo.title = tr.addRepoTitle;
    }
    const prefsBtn = $("btn-settings");
    if (prefsBtn) {
      prefsBtn.title = tr.prefsTitle;
      prefsBtn.setAttribute("aria-label", tr.prefsTitle);
    }

    const labelMap = {
      "lbl-pref-stale": tr.prefStale,
      "lbl-pref-toast": tr.prefToast,
      "lbl-pref-subagents": tr.prefSubagents,
      "lbl-pref-hidden": tr.prefHidden,
      "lbl-pref-opacity": tr.prefOpacity,
      "lbl-pref-lang": tr.prefLang,
    };
    Object.entries(labelMap).forEach(([id, txt]) => {
      const el = $(id);
      if (el) el.textContent = txt;
    });

    const repoInput = $("repo-path-input");
    if (repoInput) repoInput.placeholder = tr.repoPlaceholder;
    if ($("btn-repo-save")) $("btn-repo-save").textContent = tr.repoWatch;
    if ($("btn-repo-cancel")) $("btn-repo-cancel").textContent = tr.repoCancel;

    document.querySelectorAll("#lang-switch .lang-btn").forEach((btn) => {
      const active = btn.dataset.lang === lang;
      btn.classList.toggle("active", active);
      btn.setAttribute("aria-pressed", String(active));
    });
  }

  function currentTheme() {
    return document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark";
  }

  function renderThemeButton() {
    const theme = currentTheme();
    const tr = strings();
    const btn = $("btn-theme");
    btn.innerHTML = theme === "dark" ? ICON_SUN : ICON_MOON;
    btn.title = theme === "dark" ? tr.themeToLight : tr.themeToDark;
  }

  function formatAge(updatedAt, serverTime) {
    const diff = Math.max(0, Math.floor((serverTime || Date.now() / 1000) - updatedAt));
    const zh = currentLanguage() === "zh-CN";
    if (diff < 60) return zh ? `${diff}秒` : `${diff}s`;
    if (diff < 3600) {
      const m = Math.floor(diff / 60);
      return zh ? `${m}分` : `${m}m`;
    }
    if (diff < 86400) {
      const h = Math.floor(diff / 3600);
      return zh ? `${h}时` : `${h}h`;
    }
    const d = Math.floor(diff / 86400);
    return zh ? `${d}天` : `${d}d`;
  }

  function playSubtlePing() {
    if (!snapshot.settings.sound) return;
    try {
      const AudioCtor = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtor) return;
      if (!audioCtx) audioCtx = new AudioCtor();
      if (audioCtx.state === "suspended") audioCtx.resume();
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(660, audioCtx.currentTime);
      gain.gain.setValueAtTime(0.04, audioCtx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, audioCtx.currentTime + 0.12);
      osc.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start();
      osc.stop(audioCtx.currentTime + 0.13);
    } catch {
      // Ignore browser autoplay restrictions silently
    }
  }

  function showBanner(msg) {
    const el = $("toast-banner");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(showBanner._t);
    showBanner._t = setTimeout(() => el.classList.add("hidden"), 3500);
  }

  async function postJson(url, body = {}) {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    return res.json();
  }

  function setPillCount(id, value, suffix) {
    const el = $(id);
    const txt = el.querySelector(".pill-text");
    if (txt) txt.textContent = `${value} ${suffix}`;
    el.classList.toggle("has-items", value > 0);
  }

  function renderHeader() {
    const c = snapshot.counts || {};
    const runN = c.running || 0;
    const waitN = c.waiting || 0;
    const idleN = c.idle || 0;
    const tr = strings();

    applyLanguageTexts();
    renderThemeButton();

    setPillCount("pill-running", runN, tr.pillRun);
    setPillCount("pill-waiting", waitN, tr.pillWait);
    setPillCount("pill-idle", idleN, tr.pillIdle);

    const waitTabCount = $("wait-tab-count");
    waitTabCount.textContent = String(waitN);
    waitTabCount.classList.toggle("hidden", waitN === 0);

    $("btn-ack-all").classList.toggle("has-pending", waitN > 0);

    const soundOn = Boolean(snapshot.settings.sound);
    const soundBtn = $("btn-sound");
    soundBtn.innerHTML = soundOn ? ICON_SOUND_ON : ICON_SOUND_OFF;
    soundBtn.classList.toggle("is-active", soundOn);
    soundBtn.setAttribute("aria-pressed", String(soundOn));
    soundBtn.title = soundOn ? tr.soundTitleOn : tr.soundTitleOff;

    $("pref-stale").value = snapshot.settings.stale_minutes || 15;
    $("pref-toast").checked = Boolean(snapshot.settings.toast);
    $("pref-subagents").checked = Boolean(snapshot.settings.show_subagents);
    $("pref-hidden").checked = showHidden;
    if (!draggingOpacity) {
      applyOpacityUi(snapshot.settings.opacity);
    }

    document.title = waitN > 0 ? tr.titleWait(waitN) : tr.titleClear;

    const chips = $("repo-chips");
    chips.innerHTML = "";
    (snapshot.watched_repos || []).forEach((rp) => {
      const chip = document.createElement("span");
      chip.className = "repo-chip";
      const lbl = document.createElement("span");
      lbl.textContent = rp;
      const rm = document.createElement("button");
      rm.innerHTML = ICON_CLOSE;
      rm.title = tr.unwatchRepo;
      rm.setAttribute("aria-label", `${tr.unwatchRepo} ${rp}`);
      rm.addEventListener("click", async () => {
        const res = await postJson("/api/repos", { path: rp, action: "remove" });
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      chip.appendChild(lbl);
      chip.appendChild(rm);
      chips.appendChild(chip);
    });
  }

  function filteredSessions() {
    return (snapshot.sessions || []).filter((s) => {
      if (!showHidden && s.hidden) return false;
      if (sourceFilter !== "all" && s.source !== sourceFilter) return false;
      if (statusFilter === "waiting" && s.status !== "waiting" && s.status !== "error") return false;
      if (statusFilter === "running" && s.status !== "running") return false;
      if (statusFilter === "pinned" && !s.pinned) return false;
      return true;
    });
  }

  let agGradSeq = 0;

  function sourceIconSvg(source) {
    if (source === "antigravity") {
      agGradSeq += 1;
      const gid = `cs-ag-grad-${agGradSeq}`;
      return (
        '<svg class="src-ico" width="12" height="12" viewBox="0 0 600 600" fill="none" aria-hidden="true">' +
        `<defs><linearGradient id="${gid}" x1="40" y1="560" x2="560" y2="40" gradientUnits="userSpaceOnUse">` +
        '<stop offset="0%" stop-color="#3186FF"/><stop offset="50%" stop-color="#06B6D4"/><stop offset="100%" stop-color="#00B95C"/>' +
        "</linearGradient></defs>" +
        `<path fill="url(#${gid})" d="M543.8 563.8c33.5 25.1 83.7 8.4 37.7-37.7-138.2-134-108.9-502.5-280.6-502.5S158.5 392.1 20.4 526.1C-30 576.4 24.6 589 58 563.8c129.8-88 121.4-242.9 242.8-242.9s113 155 242.9 242.9Z"/>` +
        "</svg>"
      );
    }
    return SOURCE_ICONS[source] || SOURCE_ICONS.webhook;
  }

  function createSourcePill(source) {
    const badge = document.createElement("span");
    const normSrc = source === "antigravity" || SOURCE_ICONS[source] ? source : "webhook";
    badge.className = `source-badge source-${normSrc}`;
    badge.innerHTML = sourceIconSvg(normSrc);
    const txt = document.createElement("span");
    txt.textContent = SOURCE_LABELS[source] || source;
    badge.appendChild(txt);
    return badge;
  }

  function renderSessions() {
    const list = $("session-list");
    const items = filteredSessions();
    const tr = strings();
    list.innerHTML = "";

    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty-state";
      empty.textContent = tr.emptyCards;
      list.appendChild(empty);
      return;
    }

    items.forEach((s) => {
      const row = document.createElement("div");
      row.className = `session-row is-${s.status}${s.hidden ? " is-hidden" : ""}`;

      const top = document.createElement("div");
      top.className = "row-top";

      const left = document.createElement("div");
      left.className = "row-left";

      const dot = document.createElement("span");
      dot.className = `dot dot-${s.status}`;
      left.appendChild(dot);

      const title = document.createElement("span");
      title.className = "session-title";
      title.textContent = s.title;
      title.title = tr.dblRename;
      title.addEventListener("dblclick", async () => {
        const next = window.prompt(tr.promptRename, s.title);
        if (next !== null) {
          const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/rename`, { title: next });
          if (res.snapshot) applySnapshot(res.snapshot);
        }
      });
      left.appendChild(title);

      const ageStr = formatAge(s.updated_at, snapshot.server_time);
      if (s.status === "waiting") {
        const inlineAge = document.createElement("span");
        inlineAge.className = "age-text";
        inlineAge.textContent = ageStr;
        left.appendChild(inlineAge);
      }

      const right = document.createElement("div");
      right.className = "row-right";

      if (s.status === "waiting") {
        const ackBtn = document.createElement("button");
        ackBtn.className = "act-btn act-ack";
        ackBtn.textContent = tr.ack;
        ackBtn.addEventListener("click", async () => {
          const updated = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/ack`, {
            timestamp: s.updated_at,
          });
          applySnapshot(updated);
        });
        right.appendChild(ackBtn);
      } else {
        const age = document.createElement("span");
        age.className = "age-text";
        age.textContent = ageStr;
        right.appendChild(age);
      }

      top.appendChild(left);
      top.appendChild(right);
      row.appendChild(top);

      const prog = document.createElement("div");
      prog.className = "row-progress";
      prog.textContent = s.progress || "-";
      prog.title = s.progress || "";
      row.appendChild(prog);

      if (s.note || openNotes.has(s.id)) {
        const noteLine = document.createElement("div");
        noteLine.className = "row-note-line";
        const prefix = document.createElement("span");
        prefix.className = "note-prefix";
        prefix.textContent = "NEXT";
        const inp = document.createElement("input");
        inp.type = "text";
        inp.className = "note-input";
        inp.placeholder = tr.notePlaceholder;
        inp.value = s.note || "";
        inp.setAttribute("data-note-id", s.id);

        const saveNote = async () => {
          const val = inp.value.trim();
          if (!val) openNotes.delete(s.id);
          const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/note`, { note: val });
          if (res.snapshot) applySnapshot(res.snapshot);
        };
        inp.addEventListener("keydown", (e) => {
          if (e.key === "Enter") inp.blur();
        });
        inp.addEventListener("blur", saveNote);

        noteLine.appendChild(prefix);
        noteLine.appendChild(inp);
        row.appendChild(noteLine);
      }

      const footer = document.createElement("div");
      footer.className = "row-footer";

      const badges = document.createElement("div");
      badges.className = "card-badges";
      badges.appendChild(createSourcePill(s.source));

      if (s.overdue) {
        const ov = document.createElement("span");
        ov.className = "tag-badge tag-overdue";
        ov.textContent = `${snapshot.settings.stale_minutes || 15}${tr.overdueSuffix}`;
        badges.appendChild(ov);
      }
      if (s.pinned) {
        const pinTag = document.createElement("span");
        pinTag.className = "tag-badge tag-pin";
        pinTag.textContent = tr.pinnedTag;
        badges.appendChild(pinTag);
      }
      if (s.meta && s.meta.cost_usd !== undefined) {
        const costEl = document.createElement("span");
        costEl.className = "cost-text";
        costEl.textContent = `$${Number(s.meta.cost_usd).toFixed(2)}`;
        badges.appendChild(costEl);
      }

      const secondary = document.createElement("div");
      secondary.className = "secondary-actions";

      const pinBtn = document.createElement("button");
      pinBtn.className = "act-btn";
      pinBtn.textContent = s.pinned ? tr.unpin : tr.pin;
      pinBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/pin`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      secondary.appendChild(pinBtn);

      const noteBtn = document.createElement("button");
      noteBtn.className = "act-btn";
      noteBtn.textContent = tr.note;
      noteBtn.addEventListener("click", () => {
        if (openNotes.has(s.id)) openNotes.delete(s.id);
        else openNotes.add(s.id);
        renderSessions();
        const inp = document.querySelector(`[data-note-id="${CSS.escape(s.id)}"]`);
        if (inp) inp.focus();
      });
      secondary.appendChild(noteBtn);

      const copyBtn = document.createElement("button");
      copyBtn.className = "act-btn";
      copyBtn.textContent = tr.copy;
      copyBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/handoff`, {});
        if (res.handoff && navigator.clipboard) {
          await navigator.clipboard.writeText(res.handoff);
          showBanner(tr.copiedBanner(s.title));
        }
      });
      secondary.appendChild(copyBtn);

      if (s.workspace_path) {
        const openBtn = document.createElement("button");
        openBtn.className = "act-btn";
        openBtn.textContent = tr.open;
        openBtn.addEventListener("click", async () => {
          await postJson(`/api/sessions/${encodeURIComponent(s.id)}/open`, {});
        });
        secondary.appendChild(openBtn);
      }

      const hideBtn = document.createElement("button");
      hideBtn.className = "act-btn";
      hideBtn.textContent = s.hidden ? tr.show : tr.hide;
      hideBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/hide`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      secondary.appendChild(hideBtn);

      footer.appendChild(badges);
      footer.appendChild(secondary);
      row.appendChild(footer);

      list.appendChild(row);
    });
  }

  function applySnapshot(data) {
    if (!data) return;
    // Skip re-rendering rows while user is actively typing a note
    const activeEl = document.activeElement;
    const typingNote = activeEl && activeEl.classList && activeEl.classList.contains("note-input");
    snapshot = data;
    renderHeader();
    if (!typingNote) {
      renderSessions();
    }
  }

  // Filter & toolbar controls
  document.querySelectorAll(".ftab").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".ftab").forEach((b) => {
        b.classList.remove("active");
        b.setAttribute("aria-selected", "false");
      });
      btn.classList.add("active");
      btn.setAttribute("aria-selected", "true");
      statusFilter = btn.dataset.filter || "all";
      renderSessions();
    });
  });

  $("source-filter").addEventListener("change", (e) => {
    sourceFilter = e.target.value;
    renderSessions();
  });

  $("btn-ack-all").addEventListener("click", async () => {
    const updated = await postJson("/api/ack-all", {});
    applySnapshot(updated);
  });

  $("btn-sound").addEventListener("click", async () => {
    const res = await postJson("/api/settings", { sound: !snapshot.settings.sound });
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  $("btn-theme").addEventListener("click", () => {
    const next = currentTheme() === "dark" ? "light" : "dark";
    document.documentElement.setAttribute("data-theme", next);
    try {
      localStorage.setItem("cs_theme", next);
    } catch {
      // Ignore storage errors
    }
    renderThemeButton();
  });

  $("btn-settings").addEventListener("click", () => {
    const panel = $("settings-bar");
    panel.classList.toggle("hidden");
    const expanded = !panel.classList.contains("hidden");
    $("btn-settings").classList.toggle("is-active", expanded);
    $("btn-settings").setAttribute("aria-expanded", String(expanded));
  });

  $("pref-stale").addEventListener("change", async (e) => {
    const res = await postJson("/api/settings", { stale_minutes: Number(e.target.value || 15) });
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  $("pref-toast").addEventListener("change", async (e) => {
    if (e.target.checked && "Notification" in window && Notification.permission === "default") {
      Notification.requestPermission().catch(() => {});
    }
    const res = await postJson("/api/settings", { toast: e.target.checked });
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  $("pref-subagents").addEventListener("change", async (e) => {
    const res = await postJson("/api/settings", { show_subagents: e.target.checked });
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  $("pref-hidden").addEventListener("change", (e) => {
    showHidden = e.target.checked;
    renderSessions();
  });

  const opacityEl = $("pref-opacity");
  if (opacityEl) {
    opacityEl.addEventListener("pointerdown", () => {
      draggingOpacity = true;
    });
    opacityEl.addEventListener("input", (e) => {
      draggingOpacity = true;
      applyOpacityUi(e.target.value);
    });
    opacityEl.addEventListener("change", async (e) => {
      draggingOpacity = false;
      const val = normalizeOpacity(e.target.value);
      applyOpacityUi(val);
      snapshot.settings = { ...snapshot.settings, opacity: val };
      const res = await postJson("/api/settings", { opacity: val });
      if (res.snapshot) applySnapshot(res.snapshot);
    });
  }

  document.querySelectorAll("#lang-switch .lang-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const lang = normalizeLanguage(btn.dataset.lang);
      snapshot.settings = { ...snapshot.settings, language: lang };
      renderHeader();
      renderSessions();
      const res = await postJson("/api/settings", { language: lang });
      if (res.snapshot) applySnapshot(res.snapshot);
    });
  });

  $("btn-add-repo").addEventListener("click", () => {
    $("repo-bar").classList.toggle("hidden");
    if (!$("repo-bar").classList.contains("hidden")) $("repo-path-input").focus();
  });

  $("btn-repo-cancel").addEventListener("click", () => {
    $("repo-bar").classList.add("hidden");
  });

  $("btn-repo-save").addEventListener("click", async () => {
    const path = $("repo-path-input").value.trim();
    if (!path) return;
    const res = await postJson("/api/repos", { path, action: "add" });
    if (res.error) {
      showBanner(res.error);
      return;
    }
    $("repo-path-input").value = "";
    $("repo-bar").classList.add("hidden");
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  // Live SSE stream with polling fallback
  function connectStream() {
    const es = new EventSource("/api/stream");
    es.addEventListener("snapshot", (ev) => {
      try {
        applySnapshot(JSON.parse(ev.data));
      } catch {
        // ignore parse errors
      }
    });
    es.addEventListener("alert", (ev) => {
      try {
        const al = JSON.parse(ev.data);
        const body = al.progress || al.status.toUpperCase();
        playSubtlePing();
        showBanner(`${al.title} - ${body}`);
        if (snapshot.settings.toast && "Notification" in window && Notification.permission === "granted") {
          new Notification(`ContextSwitch: ${al.title}`, { body });
        }
      } catch {
        // ignore
      }
    });
    es.onerror = () => {
      es.close();
      setTimeout(connectStream, 3000);
    };
  }

  applyLanguageTexts();
  applyOpacityUi(snapshot.settings.opacity);
  renderThemeButton();
  fetch("/api/sessions")
    .then((r) => r.json())
    .then(applySnapshot)
    .catch(() => {});
  connectStream();
})();
