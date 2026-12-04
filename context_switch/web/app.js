(() => {
  const SOURCE_LABELS = {
    antigravity: "AGY",
    claude: "CLAUDE",
    codex: "CODEX",
    git: "GIT",
    webhook: "HOOK",
  };

  const STATE_LABELS = {
    running: "RUN",
    waiting: "WAIT",
    idle: "IDLE",
    error: "ERR",
  };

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

  function renderHeader() {
    const c = snapshot.counts || {};
    const runEl = $("pill-running");
    const waitEl = $("pill-waiting");
    const idleEl = $("pill-idle");

    runEl.textContent = `RUN ${c.running || 0}`;
    waitEl.textContent = `WAIT ${c.waiting || 0}`;
    idleEl.textContent = `IDLE ${c.idle || 0}`;

    runEl.classList.toggle("has-items", (c.running || 0) > 0);
    waitEl.classList.toggle("has-items", (c.waiting || 0) > 0);

    $("btn-sound").textContent = snapshot.settings.sound ? "Sound: ON" : "Sound: OFF";
    $("pref-stale").value = snapshot.settings.stale_minutes || 15;
    $("pref-toast").checked = Boolean(snapshot.settings.toast);
    $("pref-subagents").checked = Boolean(snapshot.settings.show_subagents);
    $("pref-hidden").checked = showHidden;

    document.title = (c.waiting || 0) > 0 ? `(${c.waiting} WAIT) ContextSwitch` : "ContextSwitch";

    const chips = $("repo-chips");
    chips.innerHTML = "";
    (snapshot.watched_repos || []).forEach((rp) => {
      const chip = document.createElement("span");
      chip.className = "repo-chip";
      const lbl = document.createElement("span");
      lbl.textContent = rp;
      const rm = document.createElement("button");
      rm.textContent = "x";
      rm.title = "Unwatch";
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
    const srcLabel = SOURCE_LABELS[s.source] || s.source.toUpperCase();
    badges.push({ text: srcLabel, cls: "tag-badge" });
    if (s.pinned) badges.push({ text: "PIN", cls: "tag-badge tag-pin" });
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
      empty.textContent = "No matching active contexts.";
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

      const st = document.createElement("span");
      st.className = `state-tag state-${s.status}`;
      st.textContent = STATE_LABELS[s.status] || s.status.toUpperCase();
      left.appendChild(st);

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

      const pinBtn = document.createElement("button");
      pinBtn.className = "act-btn";
      pinBtn.textContent = s.pinned ? "Unpin" : "Pin";
      pinBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/pin`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      right.appendChild(pinBtn);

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
      right.appendChild(noteBtn);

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
      right.appendChild(copyBtn);

      if (s.workspace_path) {
        const openBtn = document.createElement("button");
        openBtn.className = "act-btn";
        openBtn.textContent = "Open";
        openBtn.addEventListener("click", async () => {
          await postJson(`/api/sessions/${encodeURIComponent(s.id)}/open`, {});
        });
        right.appendChild(openBtn);
      }

      const hideBtn = document.createElement("button");
      hideBtn.className = "act-btn";
      hideBtn.textContent = s.hidden ? "Show" : "Hide";
      hideBtn.addEventListener("click", async () => {
        const res = await postJson(`/api/sessions/${encodeURIComponent(s.id)}/hide`, {});
        if (res.snapshot) applySnapshot(res.snapshot);
      });
      right.appendChild(hideBtn);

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
      document.querySelectorAll(".ftab").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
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

  $("btn-settings").addEventListener("click", () => {
    $("settings-bar").classList.toggle("hidden");
  });

  $("pref-stale").addEventListener("change", async (e) => {
    const res = await postJson("/api/settings", { stale_minutes: Number(e.target.value || 15) });
    if (res.snapshot) applySnapshot(res.snapshot);
  });

  $("pref-toast").addEventListener("change", async (e) => {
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
        playSubtlePing();
        showBanner(`${al.title} — ${al.progress || al.status.toUpperCase()}`);
      } catch {
        // ignore
      }
    });
    es.onerror = () => {
      es.close();
      setTimeout(connectStream, 3000);
    };
  }

  fetch("/api/sessions")
    .then((r) => r.json())
    .then(applySnapshot)
    .catch(() => {});
  connectStream();
})();
