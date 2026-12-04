(() => {
  const SOURCE_LABELS = {
    antigravity: "Antigravity",
    claude: "Claude Code",
    codex: "Codex",
    git: "Git",
    webhook: "Hook",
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

  let snapshot = {
    sessions: [],
    counts: { running: 0, waiting: 0, idle: 0, error: 0, overdue: 0, total: 0 },
    settings: { sound: true, toast: true, stale_minutes: 15, show_subagents: false },
    watched_repos: [],
    server_time: Date.now() / 1000,
  };

  let statusFilter = "all";
  let sourceFilter = "all";
  let showHidden = false;
  let openNotes = new Set();
  let audioCtx = null;

  const $ = (id) => document.getElementById(id);

  function currentTheme() {
    return document.documentElement.getAttribute("data-theme") === "light" ? "light" : "dark";
  }

  function renderThemeButton() {
    const theme = currentTheme();
    const btn = $("btn-theme");
    btn.innerHTML = theme === "dark" ? ICON_SUN : ICON_MOON;
    btn.title = theme === "dark" ? "Switch to Light appearance" : "Switch to Dark appearance";
  }

  function formatAge(updatedAt, serverTime) {
    const diff = Math.max(0, Math.floor((serverTime || Date.now() / 1000) - updatedAt));
    if (diff < 60) return `${diff}s`;
    if (diff < 3600) return `${Math.floor(diff / 60)}m`;
    if (diff < 86400) return `${Math.floor(diff / 3600)}h`;
    return `${Math.floor(diff / 86400)}d`;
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

    setPillCount("pill-running", runN, "Running");
    setPillCount("pill-waiting", waitN, "Waiting");
    setPillCount("pill-idle", idleN, "Idle");

    const waitTabCount = $("wait-tab-count");
    waitTabCount.textContent = String(waitN);
    waitTabCount.classList.toggle("hidden", waitN === 0);

    $("btn-ack-all").classList.toggle("has-pending", waitN > 0);

    const soundOn = Boolean(snapshot.settings.sound);
    const soundBtn = $("btn-sound");
    soundBtn.innerHTML = soundOn ? ICON_SOUND_ON : ICON_SOUND_OFF;
    soundBtn.classList.toggle("is-active", soundOn);
    soundBtn.setAttribute("aria-pressed", String(soundOn));
    soundBtn.title = soundOn ? "Sound alerts: ON" : "Sound alerts: OFF";

    $("pref-stale").value = snapshot.settings.stale_minutes || 15;
    $("pref-toast").checked = Boolean(snapshot.settings.toast);
    $("pref-subagents").checked = Boolean(snapshot.settings.show_subagents);
    $("pref-hidden").checked = showHidden;

    document.title = waitN > 0 ? `(${waitN} Waiting) ContextSwitch` : "ContextSwitch";

    const chips = $("repo-chips");
    chips.innerHTML = "";
    (snapshot.watched_repos || []).forEach((rp) => {
      const chip = document.createElement("span");
      chip.className = "repo-chip";
      const lbl = document.createElement("span");
      lbl.textContent = rp;
      const rm = document.createElement("button");
      rm.innerHTML = ICON_CLOSE;
      rm.title = "Unwatch repository";
      rm.setAttribute("aria-label", `Unwatch ${rp}`);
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

  function buildMetaBadges(s) {
    const badges = [];
    if (s.status === "waiting") {
      badges.push({ text: "Waiting", cls: "tag-badge tag-state-wait" });
    } else if (s.status === "running") {
      badges.push({ text: "Running", cls: "tag-badge tag-state-run" });
    } else if (s.status === "error") {
      badges.push({ text: "Error", cls: "tag-badge tag-state-err" });
    }
    const srcLabel = SOURCE_LABELS[s.source] || s.source;
    badges.push({ text: srcLabel, cls: "tag-badge" });
    if (s.pinned) badges.push({ text: "Pinned", cls: "tag-badge tag-pin" });
    if (s.overdue) badges.push({ text: `${snapshot.settings.stale_minutes || 15}m+`, cls: "tag-badge tag-overdue" });
    if (s.meta && s.meta.cost_usd !== undefined) {
      badges.push({ text: `$${Number(s.meta.cost_usd).toFixed(2)}`, cls: "tag-badge" });
    }
    return badges;
  }

  function renderSessions() {
    const list = $("session-list");
    const items = filteredSessions();
    list.innerHTML = "";

    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty-state";
      empty.textContent = "All clear. No matching active contexts.";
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
      title.title = "Double-click to rename";
      title.addEventListener("dblclick", async () => {
        const next = window.prompt("Rename context:", s.title);
        if (next !== null) {
          const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/rename`, { title: next });
          if (res.snapshot) applySnapshot(res.snapshot);
        }
      });
      left.appendChild(title);

      buildMetaBadges(s).forEach((b) => {
        const sp = document.createElement("span");
        sp.className = b.cls;
        sp.textContent = b.text;
        left.appendChild(sp);
      });

      const right = document.createElement("div");
      right.className = "row-right";

      const age = document.createElement("span");
      age.className = "age-text";
      age.textContent = formatAge(s.updated_at, snapshot.server_time);
      right.appendChild(age);

      if (s.status === "waiting") {
        const ackBtn = document.createElement("button");
        ackBtn.className = "act-btn act-ack";
        ackBtn.textContent = "Ack";
        ackBtn.addEventListener("click", async () => {
          const updated = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/ack`, {
            timestamp: s.updated_at,
          });
          applySnapshot(updated);
        });
        right.appendChild(ackBtn);
      }

      const secondary = document.createElement("div");
      secondary.className = "secondary-actions";

      const pinBtn = document.createElement("button");
      pinBtn.className = "act-btn";
      pinBtn.textContent = s.pinned ? "Unpin" : "Pin";
      pinBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/pin`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      secondary.appendChild(pinBtn);

      const noteBtn = document.createElement("button");
      noteBtn.className = "act-btn";
      noteBtn.textContent = "Note";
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
      copyBtn.textContent = "Copy";
      copyBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/handoff`, {});
        if (res.handoff && navigator.clipboard) {
          await navigator.clipboard.writeText(res.handoff);
          showBanner(`Copied handoff summary: ${s.title}`);
        }
      });
      secondary.appendChild(copyBtn);

      if (s.workspace_path) {
        const openBtn = document.createElement("button");
        openBtn.className = "act-btn";
        openBtn.textContent = "Open";
        openBtn.addEventListener("click", async () => {
          await postJson(`/api/sessions/${encodeURIComponent(s.id)}/open`, {});
        });
        secondary.appendChild(openBtn);
      }

      const hideBtn = document.createElement("button");
      hideBtn.className = "act-btn";
      hideBtn.textContent = s.hidden ? "Show" : "Hide";
      hideBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/hide`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      secondary.appendChild(hideBtn);

      right.appendChild(secondary);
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
        inp.placeholder = "Next step / parking note (Enter to save)...";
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

  renderThemeButton();
  fetch("/api/sessions")
    .then((r) => r.json())
    .then(applySnapshot)
    .catch(() => {});
  connectStream();
})();
