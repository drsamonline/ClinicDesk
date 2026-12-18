(() => {
  const state = {
    config: {},
    snapshots: [],
    sessionActive: false,
    lastFocusedEl: null,
  };

  const els = {
    guardStrip: document.getElementById("guard-strip"),
    preflightHint: document.getElementById("preflight-hint"),
    snapLabel: document.getElementById("snap-count-label"),
    sessionTitle: document.getElementById("session-title"),
    centreInput: document.getElementById("input-centre"),
    monthInput: document.getElementById("input-month"),
    regDate: document.getElementById("reg-date"),
    regRef: document.getElementById("reg-ref"),
    regDept: document.getElementById("reg-dept"),
    regStatus: document.getElementById("reg-status"),
    regNotes: document.getElementById("reg-notes"),
    regStats: document.getElementById("reg-stats-bar"),
    regTbody: document.getElementById("register-tbody"),
    snapsTbody: document.getElementById("snapshots-tbody"),
    viewRegister: document.getElementById("view-register"),
    viewSnapshots: document.getElementById("view-snapshots"),
    activityLog: document.getElementById("activity-log"),
    modal: document.getElementById("action-modal"),
    modalBox: document.querySelector(".modal-box"),
    modalTitle: document.getElementById("modal-title"),
    modalContent: document.getElementById("modal-content"),
    modalFoot: document.getElementById("modal-foot"),
  };

  function escapeHtml(raw) {
    return String(raw ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function appendLog(line) {
    const stamp = new Date().toLocaleTimeString();
    els.activityLog.textContent = `[${stamp}] ${line}\n${els.activityLog.textContent}`;
  }

  async function apiJson(url, options = {}) {
    const res = await fetch(url, {
      headers: { "Content-Type": "application/json" },
      ...options,
    });
    const data = await res.json();
    return { ok: res.ok, data };
  }

  async function refreshConfig() {
    const { data } = await apiJson("/api/config");
    state.config = data.config || {};
  }

  async function refreshPreflight() {
    const { data } = await apiJson("/api/preflight");
    const pf = data.data || {};
    const svcs = pf.services || [];
    els.preflightHint.textContent = pf.ready ? `${svcs.length} services healthy` : "Attention needed";
    els.guardStrip.innerHTML = svcs
      .slice(0, 6)
      .map((s) => `<div class="metric-chip ${s.running ? "chip-safe" : "chip-warn"}">${escapeHtml(s.name)}: ${s.running ? "UP" : "DOWN"}</div>`)
      .join("") || '<div class="metric-chip">No services checked</div>';
  }

  async function refreshSnapshots() {
    const { data } = await apiJson("/api/vault/list");
    state.snapshots = data.snapshots || [];
    els.snapLabel.textContent = `${state.snapshots.length} Snapshot(s)`;
    if (!state.snapshots.length) {
      els.snapsTbody.innerHTML = '<tr><td colspan="4" class="empty-cell">No vault backups yet. Click <strong>Delta Backup Now</strong>.</td></tr>';
      return;
    }
    els.snapsTbody.innerHTML = state.snapshots
      .map((s) => `
        <tr>
          <td><strong>${escapeHtml(s.name)}</strong><div class="mono-sub">${escapeHtml(s.path)}</div></td>
          <td class="num">${Math.round(Number(s.size_bytes || 0) / 1024)} KB</td>
          <td class="mono-sub">${escapeHtml(String(s.sha256 || "").slice(0, 12))}</td>
          <td><button type="button" class="mini-btn btn-snap-restore" data-path="${escapeHtml(s.path)}">Restore</button></td>
        </tr>`)
      .join("");
  }

  async function refreshRegister() {
    const centre = encodeURIComponent(els.centreInput.value.trim() || "Main");
    const month = encodeURIComponent(els.monthInput.value.trim());
    const { data } = await apiJson(`/api/register?centre=${centre}&month=${month}`);
    const entries = data.entries || [];
    const stats = data.stats || {};
    const deptText = Object.entries(stats.departments || {}).map(([k, v]) => `${k}: ${v}`).join(" | ");
    els.regStats.textContent = `Total Slots (${els.centreInput.value.trim() || "Main"}): ${stats.total || 0}${deptText ? " • " + deptText : ""}`;
    if (!entries.length) {
      els.regTbody.innerHTML = '<tr><td colspan="6" class="empty-cell">No entries matching this centre/month filter.</td></tr>';
      return;
    }
    els.regTbody.innerHTML = entries
      .map((e) => `
        <tr>
          <td class="num">${escapeHtml(e.entry_date)}</td>
          <td><strong>${escapeHtml(e.patient_ref)}</strong></td>
          <td>${escapeHtml(e.department)}</td>
          <td>${escapeHtml(e.status)}</td>
          <td>${escapeHtml(e.notes)}</td>
          <td class="no-print"><button type="button" class="mini-btn btn-del-reg" data-id="${escapeHtml(e.id)}">Remove</button></td>
        </tr>`)
      .join("");
  }

  function closeModal() {
    els.modal.hidden = true;
    els.modalContent.innerHTML = "";
    els.modalFoot.innerHTML = "";
    if (state.lastFocusedEl && typeof state.lastFocusedEl.focus === "function") state.lastFocusedEl.focus();
  }

  function openModal(title, htmlBody, buttons = []) {
    state.lastFocusedEl = document.activeElement;
    els.modalTitle.textContent = title;
    els.modalContent.innerHTML = htmlBody;
    els.modalFoot.innerHTML = "";
    buttons.forEach((btn) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = btn.primary ? "btn-primary" : "mini-btn";
      b.textContent = btn.label;
      b.addEventListener("click", btn.onClick);
      els.modalFoot.appendChild(b);
    });
    const close = document.createElement("button");
    close.type = "button";
    close.className = "mini-btn";
    close.textContent = "Close";
    close.addEventListener("click", closeModal);
    els.modalFoot.appendChild(close);
    els.modal.hidden = false;
    els.modalBox.focus();
  }

  document.getElementById("btn-preflight").addEventListener("click", () => {
    refreshPreflight();
    appendLog("Refreshed workstation service & path pre-flight status.");
  });

  document.getElementById("btn-backup").addEventListener("click", async () => {
    const { ok, data } = await apiJson("/api/vault/backup", { method: "POST", body: JSON.stringify({}) });
    if (!ok) { appendLog(data.error || "Backup failed."); return; }
    const r = data.result || {};
    appendLog(r.skipped_unchanged ? `Delta unchanged (${String(r.sha256 || "").slice(0, 12)}) -> skipped duplicate.` : `Created snapshot: ${r.snapshot} (${r.files} files)`);
    await refreshSnapshots();
  });

  document.getElementById("btn-session-toggle").addEventListener("click", async () => {
    const nextMode = state.sessionActive ? "stop" : "start";
    const { ok, data } = await apiJson("/api/session", { method: "POST", body: JSON.stringify({ mode: nextMode }) });
    if (ok) {
      state.sessionActive = nextMode === "start";
      els.sessionTitle.textContent = state.sessionActive ? "End Work Session" : "Start Work Session";
    }
    appendLog((data.session || {}).message || data.error || "Session updated.");
  });

  document.getElementById("btn-launch-app").addEventListener("click", async () => {
    const { data } = await apiJson("/api/launch", { method: "POST", body: JSON.stringify({}) });
    appendLog(data.output || data.error || "Launch attempted.");
  });

  document.getElementById("btn-export-csv").addEventListener("click", () => {
    const centre = encodeURIComponent(els.centreInput.value.trim() || "Main");
    const month = encodeURIComponent(els.monthInput.value.trim());
    window.location.href = `/api/register/export.csv?centre=${centre}&month=${month}`;
  });

  document.getElementById("btn-print-reg").addEventListener("click", () => window.print());

  document.getElementById("btn-doctor").addEventListener("click", async () => {
    const { data } = await apiJson("/api/doctor");
    const d = data.data || {};
    openModal(
      "ClinicDesk System Doctor",
      `<div><strong>Version:</strong> ${escapeHtml(d.version || "1.0.0")}</div>
       <div><strong>PowerShell:</strong> ${d.powershell ? "OK" : "Missing"} &bull; <strong>sc.exe:</strong> ${d.sc_exe ? "OK" : "Missing"}</div>
       <div><strong>WinForge Focus Bridge:</strong> ${d.winforge_available ? escapeHtml(d.winforge_path) : "Standalone Mode"}</div>`
    );
  });

  document.getElementById("btn-config-open").addEventListener("click", async () => {
    await refreshConfig();
    const c = state.config;
    openModal(
      "Workstation Vault & App Configuration",
      `<label class="cfg-row">Backup Source Folders (comma-separated)
         <input type="text" id="cfg-srcs" class="text-input" value="${escapeHtml((c.sources || []).join(", "))}">
       </label>
       <label class="cfg-row">Backup Destination Folder <button type="button" class="mini-btn" id="cfg-browse-dest" style="width:fit-content">Browse...</button>
         <input type="text" id="cfg-dest" class="text-input" value="${escapeHtml(c.dest || "")}">
       </label>
       <label class="cfg-row">Snapshots to Keep
         <input type="number" id="cfg-keep" class="text-input" min="1" max="90" value="${escapeHtml(c.keep || 7)}">
       </label>
       <label class="cfg-row">Watched Windows Services (comma-separated, optional)
         <input type="text" id="cfg-svcs" class="text-input" value="${escapeHtml(c.services || "")}">
       </label>
       <label class="cfg-row">Quick Launch Executable Path (optional)
         <input type="text" id="cfg-app" class="text-input" value="${escapeHtml(c.quick_app || "")}">
       </label>`,
      [{
        label: "Save Settings",
        primary: true,
        onClick: async () => {
          const payload = {
            sources: document.getElementById("cfg-srcs").value.split(",").map((s) => s.trim()).filter(Boolean),
            dest: document.getElementById("cfg-dest").value.trim(),
            keep: Number(document.getElementById("cfg-keep").value || 7),
            services: document.getElementById("cfg-svcs").value.trim(),
            quick_app: document.getElementById("cfg-app").value.trim(),
          };
          closeModal();
          await apiJson("/api/config", { method: "POST", body: JSON.stringify(payload) });
          await refreshConfig();
          await refreshPreflight();
          await refreshSnapshots();
          appendLog("Saved workstation vault & service settings to local SQLite.");
        },
      }]
    );
    document.getElementById("cfg-browse-dest").addEventListener("click", async () => {
      const { data } = await apiJson("/api/browse", { method: "POST" });
      if (data.path) document.getElementById("cfg-dest").value = data.path;
    });
  });

  function openRestoreModal(preselectPath = "") {
    if (!state.snapshots.length) {
      openModal("Restore Snapshot", "<p>No backups recorded yet in configured destination.</p>");
      return;
    }
    const opts = state.snapshots.map((s) => `<option value="${escapeHtml(s.path)}" ${s.path === preselectPath ? "selected" : ""}>${escapeHtml(s.name)}</option>`).join("");
    openModal(
      "Restore Vault Snapshot",
      `<label class="cfg-row">Snapshot Archive <select id="rb-snap" class="text-input">${opts}</select></label>
       <label class="cfg-row">Restore Target Folder <input type="text" id="rb-dest" class="text-input" placeholder="e.g. C:\\Restore_Test"></label>`,
      [{
        label: "Extract Restore",
        primary: true,
        onClick: async () => {
          const snapshot = document.getElementById("rb-snap").value;
          const dest = document.getElementById("rb-dest").value.trim();
          closeModal();
          const { data } = await apiJson("/api/vault/restore", { method: "POST", body: JSON.stringify({ snapshot, dest }) });
          appendLog(data.output || data.error || "Restore finished.");
        },
      }]
    );
  }

  document.getElementById("btn-restore-open").addEventListener("click", () => openRestoreModal());
  els.snapsTbody.addEventListener("click", (ev) => {
    const btn = ev.target.closest(".btn-snap-restore");
    if (btn) openRestoreModal(btn.getAttribute("data-path") || "");
  });

  document.getElementById("register-form").addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const { ok, data } = await apiJson("/api/register", {
      method: "POST",
      body: JSON.stringify({
        entry_date: els.regDate.value,
        centre: els.centreInput.value.trim() || "Main",
        patient_ref: els.regRef.value.trim(),
        department: els.regDept.value.trim() || "General",
        status: els.regStatus.value,
        notes: els.regNotes.value.trim(),
      }),
    });
    if (!ok) { appendLog(data.error || "Add failed."); return; }
    els.regRef.value = "";
    els.regNotes.value = "";
    await refreshRegister();
  });

  els.regTbody.addEventListener("click", async (ev) => {
    const btn = ev.target.closest(".btn-del-reg");
    if (!btn) return;
    await apiJson(`/api/register/${btn.getAttribute("data-id")}`, { method: "DELETE" });
    await refreshRegister();
  });

  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const view = btn.getAttribute("data-view");
      document.querySelectorAll(".tab-btn").forEach((b) => {
        const act = b === btn;
        b.classList.toggle("active", act);
        b.setAttribute("aria-selected", String(act));
      });
      els.viewRegister.hidden = view !== "register";
      els.viewSnapshots.hidden = view !== "snapshots";
    });
  });

  els.centreInput.addEventListener("change", refreshRegister);
  els.monthInput.addEventListener("change", refreshRegister);
  document.getElementById("btn-clear-log").addEventListener("click", () => { els.activityLog.textContent = "Log cleared."; });
  document.getElementById("modal-close").addEventListener("click", closeModal);
  document.addEventListener("keydown", (ev) => { if (ev.key === "Escape" && !els.modal.hidden) closeModal(); });

  els.regDate.value = new Date().toISOString().slice(0, 10);
  refreshConfig().then(() => {
    refreshPreflight();
    refreshSnapshots();
    refreshRegister();
  });
})();
