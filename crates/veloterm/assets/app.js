(() => {
  const I18N = {
    vi: {
      open_new_tab: "Mở tab mới",
      settings_shortcut: "Cài đặt (Alt + .)",
      tab_general: "Chung",
      tab_appearance: "Giao diện & Màu sắc",
      tab_typography: "Phông chữ & Con trỏ",
      tab_shortcuts: "Phím tắt",
      lbl_language: "Ngôn ngữ giao diện",
      desc_language: "Chuyển đổi giữa Tiếng Việt và Tiếng Anh",
      lbl_default_shell: "Shell mặc định",
      desc_default_shell: "Shell được mở tự động khi khởi động hoặc tạo tab mới",
      lbl_startup_dir: "Thư mục khởi động",
      desc_startup_dir: "Để trống để trỏ thẳng vào thư mục User hệ thống (%USERPROFILE%)",
      lbl_hotkey: "Phím tắt mở nhanh toàn cục",
      desc_hotkey: "Gọi hoặc ẩn nhanh cửa sổ terminal ở bất kỳ đâu trên Windows",
      lbl_hide_tray: "Ẩn xuống khay hệ thống khi đóng",
      desc_hide_tray: "Giữ chạy nền để mở tức thì bằng phím tắt Alt + T",
      lbl_custom_prompt: "Giao diện dòng lệnh tối giản",
      desc_custom_prompt: "Hiển thị user@host đường_dẫn % cho PowerShell và tự cập nhật thanh tiêu đề",
      lbl_copy_select: "Tự sao chép khi bôi đen",
      desc_copy_select: "Tự động copy nội dung vào clipboard khi chọn văn bản",
      lbl_effect: "Hiệu ứng nền trong suốt",
      desc_effect: "Acrylic & Blur hoạt động tốt trên cả Windows 10 và Windows 11",
      lbl_opacity: "Độ mờ nền (Opacity)",
      desc_opacity: "Điều chỉnh độ trong suốt của lớp kính",
      lbl_tint: "Màu nền (Solid Background)",
      desc_tint: "Màu nền đơn sắc cho cửa sổ terminal",
      lbl_theme: "Bảng màu (Color Theme)",
      desc_theme: "Tông màu chữ và ANSI cho terminal",
      lbl_font_family: "Phông chữ (Font Family)",
      desc_font_family: "Hỗ trợ đầy đủ dấu Tiếng Việt Unicode & Nerd Fonts",
      lbl_font_presets: "Chọn nhanh phông chữ",
      desc_font_presets: "Các font monospace hiển thị tiếng Việt sắc nét",
      lbl_font_size: "Cỡ chữ (Font Size)",
      desc_font_size: "Có thể chỉnh nhanh bằng Alt + = / Alt + - / Alt + 0",
      lbl_line_height: "Chiều cao dòng (Line Height)",
      desc_line_height: "Khoảng cách giữa các dòng để dấu tiếng Việt thoáng hơn",
      lbl_cursor_style: "Kiểu con trỏ",
      desc_cursor_style: "Block, Underline hoặc Bar",
      lbl_cursor_blink: "Nhấp nháy con trỏ",
      desc_cursor_blink: "Bật/tắt hiệu ứng nháy con trỏ",
      lbl_scrollback: "Bộ đệm cuộn (Scrollback)",
      desc_scrollback: "Số dòng lịch sử tối đa giữ lại mỗi tab",
      sc_quick_open: "Mở / Ẩn nhanh toàn cục",
      sc_settings: "Mở / Đóng Cài đặt",
      sc_new_tab: "Tạo tab mới",
      sc_close_tab: "Đóng tab hiện tại",
      sc_next_tab: "Chuyển tab tiếp theo",
      sc_prev_tab: "Chuyển tab trước đó",
      sc_jump_tab: "Chuyển nhanh đến tab 1-9",
      sc_copy: "Sao chép / Ngắt lệnh (SIGINT)",
      sc_paste: "Dán từ Clipboard",
      sc_zoom_in: "Phóng to cỡ chữ",
      sc_zoom_out: "Thu nhỏ cỡ chữ",
      sc_zoom_reset: "Cỡ chữ mặc định",
      sc_fullscreen: "Toàn màn hình",
      lbl_config_file: "Tệp cấu hình:",
      btn_reset: "Khôi phục mặc định",
      btn_save: "Lưu & Áp dụng",
      not_installed: "(Chưa cài)"
    },
    en: {
      open_new_tab: "Open New Tab",
      settings_shortcut: "Settings (Alt + .)",
      tab_general: "General",
      tab_appearance: "Appearance & Colors",
      tab_typography: "Typography & Cursor",
      tab_shortcuts: "Shortcuts",
      lbl_language: "Interface Language",
      desc_language: "Switch between Vietnamese and English",
      lbl_default_shell: "Default Shell",
      desc_default_shell: "Shell launched on startup and new tabs",
      lbl_startup_dir: "Startup Directory",
      desc_startup_dir: "Leave blank to open directly in system User folder (%USERPROFILE%)",
      lbl_hotkey: "Global Quick-Launch Hotkey",
      desc_hotkey: "Show or hide VeloTerm from anywhere in Windows",
      lbl_hide_tray: "Minimize to Tray on Close",
      desc_hide_tray: "Keep running in background for instant Alt + T recall",
      lbl_custom_prompt: "Minimalist Prompt Style",
      desc_custom_prompt: "Display user@host path % in PowerShell with live titlebar path",
      lbl_copy_select: "Copy on Select",
      desc_copy_select: "Automatically copy selected text to clipboard",
      lbl_effect: "Backdrop Transparency Effect",
      desc_effect: "Acrylic & Blur work smoothly on both Windows 10 and Windows 11",
      lbl_opacity: "Background Opacity",
      desc_opacity: "Adjust glass translucency level",
      lbl_tint: "Background Color (Solid)",
      desc_tint: "Solid background color for the terminal window",
      lbl_theme: "Color Theme",
      desc_theme: "Terminal ANSI & foreground palette",
      lbl_font_family: "Font Family",
      desc_font_family: "Full Vietnamese Unicode & Nerd Font support",
      lbl_font_presets: "Quick Font Presets",
      desc_font_presets: "Crisp monospace fonts with Vietnamese diacritics",
      lbl_font_size: "Font Size",
      desc_font_size: "Also adjustable via Alt + = / Alt + - / Alt + 0",
      lbl_line_height: "Line Height",
      desc_line_height: "Extra vertical spacing for clean Vietnamese accents",
      lbl_cursor_style: "Cursor Style",
      desc_cursor_style: "Block, Underline, or Bar",
      lbl_cursor_blink: "Cursor Blink",
      desc_cursor_blink: "Toggle blinking cursor",
      lbl_scrollback: "Scrollback Buffer",
      desc_scrollback: "Maximum history lines kept per tab",
      sc_quick_open: "Global Quick Show / Hide",
      sc_settings: "Open / Close Settings",
      sc_new_tab: "New Tab",
      sc_close_tab: "Close Current Tab",
      sc_next_tab: "Next Tab",
      sc_prev_tab: "Previous Tab",
      sc_jump_tab: "Jump to Tab 1-9",
      sc_copy: "Copy Selection / Interrupt (SIGINT)",
      sc_paste: "Paste from Clipboard",
      sc_zoom_in: "Zoom In Font",
      sc_zoom_out: "Zoom Out Font",
      sc_zoom_reset: "Reset Font Size",
      sc_fullscreen: "Toggle Fullscreen",
      lbl_config_file: "Config file:",
      btn_reset: "Reset Defaults",
      btn_save: "Save & Apply",
      not_installed: "(Not installed)"
    }
  };

  const THEMES = {
    velvet_dark: {
      background: "rgba(0,0,0,0)",
      foreground: "#e4e4e7",
      cursor: "#ffffff",
      cursorAccent: "#18181c",
      selectionBackground: "rgba(96, 165, 250, 0.32)",
      black: "#27272a", red: "#f87171", green: "#4ade80", yellow: "#facc15",
      blue: "#60a5fa", magenta: "#c084fc", cyan: "#22d3ee", white: "#e4e4e7",
      brightBlack: "#52525b", brightRed: "#fca5a5", brightGreen: "#86efac", brightYellow: "#fde047",
      brightBlue: "#93c5fd", brightMagenta: "#d8b4fe", brightCyan: "#67e8f9", brightWhite: "#ffffff"
    },
    tokyo_night: {
      background: "rgba(0,0,0,0)",
      foreground: "#c0caf5",
      cursor: "#c0caf5",
      cursorAccent: "#1a1b26",
      selectionBackground: "rgba(122, 162, 247, 0.3)",
      black: "#15161e", red: "#f7768e", green: "#9ece6a", yellow: "#e0af68",
      blue: "#7aa2f7", magenta: "#bb9af7", cyan: "#7dcfff", white: "#a9b1d6",
      brightBlack: "#414868", brightRed: "#f7768e", brightGreen: "#9ece6a", brightYellow: "#e0af68",
      brightBlue: "#7aa2f7", brightMagenta: "#bb9af7", brightCyan: "#7dcfff", brightWhite: "#c0caf5"
    },
    dracula: {
      background: "rgba(0,0,0,0)",
      foreground: "#f8f8f2",
      cursor: "#f8f8f2",
      cursorAccent: "#282a36",
      selectionBackground: "rgba(189, 147, 249, 0.3)",
      black: "#21222c", red: "#ff5555", green: "#50fa7b", yellow: "#f1fa8c",
      blue: "#bd93f9", magenta: "#ff79c6", cyan: "#8be9fd", white: "#f8f8f2",
      brightBlack: "#6272a4", brightRed: "#ff6e6e", brightGreen: "#69ff94", brightYellow: "#ffffa5",
      brightBlue: "#d6acff", brightMagenta: "#ff92df", brightCyan: "#a4ffff", brightWhite: "#ffffff"
    },
    catppuccin: {
      background: "rgba(0,0,0,0)",
      foreground: "#cdd6f4",
      cursor: "#f5e0dc",
      cursorAccent: "#1e1e2e",
      selectionBackground: "rgba(137, 180, 250, 0.3)",
      black: "#45475a", red: "#f38ba8", green: "#a6e3a1", yellow: "#f9e2af",
      blue: "#89b4fa", magenta: "#f5c2e7", cyan: "#94e2d5", white: "#bac2de",
      brightBlack: "#585b70", brightRed: "#f38ba8", brightGreen: "#a6e3a1", brightYellow: "#f9e2af",
      brightBlue: "#89b4fa", brightMagenta: "#f5c2e7", brightCyan: "#94e2d5", brightWhite: "#a6adc8"
    },
    nord: {
      background: "rgba(0,0,0,0)",
      foreground: "#d8dee9",
      cursor: "#d8dee9",
      cursorAccent: "#2e3440",
      selectionBackground: "rgba(136, 192, 208, 0.3)",
      black: "#3b4252", red: "#bf616a", green: "#a3be8c", yellow: "#ebcb8b",
      blue: "#81a1c1", magenta: "#b48ead", cyan: "#88c0d0", white: "#e5e9f0",
      brightBlack: "#4c566a", brightRed: "#bf616a", brightGreen: "#a3be8c", brightYellow: "#ebcb8b",
      brightBlue: "#81a1c1", brightMagenta: "#b48ead", brightCyan: "#8fbcbb", brightWhite: "#eceff4"
    },
    one_dark: {
      background: "rgba(0,0,0,0)",
      foreground: "#abb2bf",
      cursor: "#528bff",
      cursorAccent: "#282c34",
      selectionBackground: "rgba(97, 175, 239, 0.3)",
      black: "#282c34", red: "#e06c75", green: "#98c379", yellow: "#e5c07b",
      blue: "#61afef", magenta: "#c678dd", cyan: "#56b6c2", white: "#abb2bf",
      brightBlack: "#5c6370", brightRed: "#e06c75", brightGreen: "#98c379", brightYellow: "#e5c07b",
      brightBlue: "#61afef", brightMagenta: "#c678dd", brightCyan: "#56b6c2", brightWhite: "#ffffff"
    }
  };

  let config = null;
  let shells = [];
  let userDir = "C:\\Users";
  let configPath = "";
  let nextTabId = 1;
  let activeTabId = null;
  const tabs = new Map(); // tabId -> { id, shellId, title, cwd, el, term, fitAddon, decoder }

  let clipboardReqId = 1;
  const clipboardResolvers = new Map();

  function send(msg) {
    if (window.ipc && window.ipc.postMessage) {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }

  function requestClipboardRead() {
    return new Promise((resolve) => {
      const id = clipboardReqId++;
      clipboardResolvers.set(id, resolve);
      send({ cmd: "clipboard_read", req_id: id });
      setTimeout(() => {
        if (clipboardResolvers.has(id)) {
          clipboardResolvers.delete(id);
          resolve("");
        }
      }, 1500);
    });
  }

  function hexToRgb(hex) {
    const clean = (hex || "#18181c").replace("#", "");
    if (clean.length !== 6) return [24, 24, 28];
    return [
      parseInt(clean.slice(0, 2), 16) || 24,
      parseInt(clean.slice(2, 4), 16) || 24,
      parseInt(clean.slice(4, 6), 16) || 28
    ];
  }

  function t(key) {
    const lang = (config && config.language) || "vi";
    return (I18N[lang] && I18N[lang][key]) || I18N.vi[key] || key;
  }

  function applyLanguage() {
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key) el.textContent = t(key);
    });
    renderShellMenu();
    const activeNav = document.querySelector(".nav-item.active");
    if (activeNav) {
      document.getElementById("settings-section-title").textContent = activeNav.textContent;
    }
  }

  function applyAppearance(cfg) {
    const [r, g, b] = hexToRgb(cfg.tint_color);
    const root = document.documentElement.style;
    root.setProperty("--tint-r", r);
    root.setProperty("--tint-g", g);
    root.setProperty("--tint-b", b);

    const themeObj = THEMES[cfg.theme] || THEMES.velvet_dark;
    tabs.forEach((tab) => {
      tab.term.options.fontFamily = cfg.font_family;
      tab.term.options.fontSize = cfg.font_size;
      tab.term.options.lineHeight = cfg.line_height;
      tab.term.options.cursorStyle = cfg.cursor_style;
      tab.term.options.cursorBlink = cfg.cursor_blink;
      tab.term.options.scrollback = cfg.scrollback;
      tab.term.options.theme = themeObj;
      fitTab(tab);
    });
  }

  function renderShellMenu() {
    const list = document.getElementById("shell-list");
    const select = document.getElementById("cfg-default-shell");
    if (!list || !select) return;

    list.innerHTML = "";
    const prevVal = select.value || (config && config.default_shell) || "pwsh";
    select.innerHTML = "";

    shells.forEach((sh) => {
      const btn = document.createElement("button");
      btn.className = "dropdown-item";
      btn.disabled = !sh.available;
      btn.innerHTML = `<span class="badge badge-${sh.id}">${sh.badge}</span><span>${sh.name}${sh.available ? "" : " " + t("not_installed")}</span>`;
      btn.addEventListener("click", () => {
        hideDropdown();
        createTab(sh.id);
      });
      list.appendChild(btn);

      const opt = document.createElement("option");
      opt.value = sh.id;
      opt.textContent = sh.name + (sh.available ? "" : " " + t("not_installed"));
      select.appendChild(opt);
    });
    select.value = prevVal;
  }

  function renderTabs() {
    const bar = document.getElementById("tabbar");
    const container = document.getElementById("tabs-container");
    container.innerHTML = "";

    if (tabs.size <= 1) {
      bar.classList.add("hidden");
    } else {
      bar.classList.remove("hidden");
      tabs.forEach((tab) => {
        const pill = document.createElement("div");
        pill.className = "tab-pill" + (tab.id === activeTabId ? " active" : "");
        const shInfo = shells.find((s) => s.id === tab.shellId) || { badge: "SH", name: tab.shellId };
        const shortCwd = tab.cwd.split(/[\\/]/).filter(Boolean).pop() || tab.cwd;
        pill.innerHTML = `
          <span class="badge badge-${tab.shellId}">${shInfo.badge}</span>
          <span class="tab-pill-title">${shortCwd}</span>
          <button class="tab-pill-close" title="Close (Ctrl+W)">×</button>
        `;
        pill.addEventListener("click", (e) => {
          if (e.target.classList.contains("tab-pill-close")) {
            closeTab(tab.id);
          } else {
            activateTab(tab.id);
          }
        });
        container.appendChild(pill);
      });
    }

    const active = tabs.get(activeTabId);
    if (active) {
      document.getElementById("title-cwd").textContent = active.cwd || userDir;
    }
    requestAnimationFrame(() => {
      const cur = tabs.get(activeTabId);
      if (cur) fitTab(cur);
    });
  }

  function fitTab(tab) {
    try {
      tab.fitAddon.fit();
      const cols = tab.term.cols;
      const rows = tab.term.rows;
      if (cols > 0 && rows > 0) {
        send({ cmd: "pty_resize", tab_id: tab.id, cols, rows });
      }
    } catch (_) {}
  }

  function activateTab(tabId) {
    if (!tabs.has(tabId)) return;
    activeTabId = tabId;
    tabs.forEach((tab) => {
      if (tab.id === tabId) {
        tab.el.classList.add("active");
      } else {
        tab.el.classList.remove("active");
      }
    });
    renderTabs();
    const active = tabs.get(tabId);
    if (active) {
      setTimeout(() => {
        fitTab(active);
        active.term.focus();
      }, 10);
    }
  }

  function closeTab(tabId) {
    const tab = tabs.get(tabId);
    if (!tab) return;
    send({ cmd: "close_tab", tab_id: tabId });
    tab.term.dispose();
    tab.el.remove();
    tabs.delete(tabId);

    if (tabs.size === 0) {
      send({ cmd: "window_close" });
      return;
    }
    if (activeTabId === tabId) {
      const lastId = Array.from(tabs.keys()).pop();
      activateTab(lastId);
    } else {
      renderTabs();
    }
  }

  function createTab(shellId) {
    const id = nextTabId++;
    const resolvedShell = shellId || (config && config.default_shell) || "pwsh";

    const pane = document.createElement("div");
    pane.className = "term-pane";
    document.getElementById("terminal-container").appendChild(pane);

    const themeObj = THEMES[(config && config.theme) || "velvet_dark"] || THEMES.velvet_dark;
    const term = new window.Terminal({
      allowTransparency: true,
      allowProposedApi: true,
      fontFamily: config.font_family,
      fontSize: config.font_size,
      lineHeight: config.line_height,
      cursorStyle: config.cursor_style,
      cursorBlink: config.cursor_blink,
      scrollback: config.scrollback,
      theme: themeObj,
      windowsMode: false
    });

    const fitAddon = new window.FitAddon.FitAddon();
    term.loadAddon(fitAddon);
    if (window.WebLinksAddon && window.WebLinksAddon.WebLinksAddon) {
      term.loadAddon(new window.WebLinksAddon.WebLinksAddon());
    }
    if (window.Unicode11Addon && window.Unicode11Addon.Unicode11Addon) {
      const unicode11 = new window.Unicode11Addon.Unicode11Addon();
      term.loadAddon(unicode11);
      term.unicode.activeVersion = "11";
    }

    term.open(pane);

    // Track OSC 9;9 (Windows Terminal CWD) to update titlebar live
    term.parser.registerOscHandler(9, (data) => {
      if (data.startsWith("9;")) {
        const newPath = data.slice(2).trim();
        if (newPath) {
          const entry = tabs.get(id);
          if (entry) {
            entry.cwd = newPath;
            if (activeTabId === id) {
              document.getElementById("title-cwd").textContent = newPath;
            }
            if (tabs.size > 1) renderTabs();
          }
        }
        return true;
      }
      return false;
    });

    // Right-click paste / copy (classic Windows Terminal UX)
    pane.addEventListener("contextmenu", async (e) => {
      e.preventDefault();
      if (term.hasSelection()) {
        send({ cmd: "clipboard_write", text: term.getSelection() });
        term.clearSelection();
      } else {
        const txt = await requestClipboardRead();
        if (txt) send({ cmd: "pty_input", tab_id: id, data: txt });
      }
    });

    term.onSelectionChange(() => {
      if (config && config.copy_on_select && term.hasSelection()) {
        send({ cmd: "clipboard_write", text: term.getSelection() });
      }
    });

    // Custom key handler for Windows shortcuts inside xterm
    term.attachCustomKeyEventHandler((ev) => {
      if (ev.type !== "keydown") return true;

      // Alt + . -> Settings (handled in capture listener too; return false so xterm ignores it)
      if (ev.altKey && !ev.ctrlKey && (ev.key === "." || ev.code === "Period")) {
        return false;
      }

      // Alt + = / Alt + - / Alt + 0 -> Font Zoom (return false so xterm doesn't emit ESC sequences)
      if (ev.altKey && !ev.ctrlKey && (ev.code === "Equal" || ev.code === "NumpadAdd" || ev.code === "Minus" || ev.code === "NumpadSubtract" || ev.code === "Digit0" || ev.code === "Numpad0")) {
        return false;
      }

      // Ctrl + C -> Copy if selected, else SIGINT
      if (ev.ctrlKey && !ev.altKey && !ev.shiftKey && ev.code === "KeyC") {
        if (term.hasSelection()) {
          ev.preventDefault();
          send({ cmd: "clipboard_write", text: term.getSelection() });
          term.clearSelection();
          return false;
        }
        return true;
      }

      // Ctrl + Shift + C -> Always Copy
      if (ev.ctrlKey && ev.shiftKey && !ev.altKey && ev.code === "KeyC") {
        ev.preventDefault();
        if (term.hasSelection()) {
          send({ cmd: "clipboard_write", text: term.getSelection() });
          term.clearSelection();
        }
        return false;
      }

      // Ctrl + V or Ctrl + Shift + V -> Paste
      if (ev.ctrlKey && !ev.altKey && ev.code === "KeyV") {
        ev.preventDefault();
        requestClipboardRead().then((txt) => {
          if (txt) send({ cmd: "pty_input", tab_id: id, data: txt });
        });
        return false;
      }

      // Ctrl + T / Ctrl + Shift + T -> New Tab
      if (ev.ctrlKey && !ev.altKey && ev.code === "KeyT") {
        ev.preventDefault();
        createTab(config.default_shell);
        return false;
      }

      // Ctrl + W -> Close Tab
      if (ev.ctrlKey && !ev.altKey && ev.code === "KeyW") {
        ev.preventDefault();
        closeTab(id);
        return false;
      }

      // Ctrl + Tab / Ctrl + Shift + Tab -> Cycle Tabs
      if (ev.ctrlKey && !ev.altKey && ev.code === "Tab") {
        ev.preventDefault();
        cycleTab(ev.shiftKey ? -1 : 1);
        return false;
      }

      // Ctrl + 1..9 -> Jump to Tab
      if (ev.ctrlKey && !ev.altKey && !ev.shiftKey && ev.key >= "1" && ev.key <= "9") {
        const idx = parseInt(ev.key, 10) - 1;
        const ids = Array.from(tabs.keys());
        if (ids[idx] !== undefined) {
          ev.preventDefault();
          activateTab(ids[idx]);
          return false;
        }
      }

      // Ctrl + = / - / 0 -> Font Zoom
      if (ev.ctrlKey && !ev.altKey && (ev.code === "Equal" || ev.code === "NumpadAdd" || ev.key === "=" || ev.key === "+")) {
        ev.preventDefault();
        adjustFontSize(1);
        return false;
      }
      if (ev.ctrlKey && !ev.altKey && (ev.code === "Minus" || ev.code === "NumpadSubtract" || ev.key === "-")) {
        ev.preventDefault();
        adjustFontSize(-1);
        return false;
      }
      if (ev.ctrlKey && !ev.altKey && (ev.code === "Digit0" || ev.code === "Numpad0" || ev.key === "0")) {
        ev.preventDefault();
        setFontSize(14);
        return false;
      }

      // Alt + Enter or F11 -> Fullscreen
      if ((ev.altKey && ev.code === "Enter") || ev.code === "F11") {
        ev.preventDefault();
        send({ cmd: "window_toggle_fullscreen" });
        return false;
      }

      return true;
    });

    term.onData((data) => {
      send({ cmd: "pty_input", tab_id: id, data });
    });

    const tabObj = {
      id,
      shellId: resolvedShell,
      cwd: userDir,
      el: pane,
      term,
      fitAddon,
      decoder: new TextDecoder("utf-8", { fatal: false })
    };
    tabs.set(id, tabObj);
    activateTab(id);

    setTimeout(() => {
      fitAddon.fit();
      send({
        cmd: "spawn_tab",
        tab_id: id,
        shell_id: resolvedShell,
        cols: term.cols || 100,
        rows: term.rows || 30
      });
    }, 20);
  }

  function cycleTab(dir) {
    const ids = Array.from(tabs.keys());
    if (ids.length <= 1) return;
    const idx = ids.indexOf(activeTabId);
    const nextIdx = (idx + dir + ids.length) % ids.length;
    activateTab(ids[nextIdx]);
  }

  function adjustFontSize(delta) {
    setFontSize(Math.max(10, Math.min(28, (config.font_size || 14) + delta)));
  }

  function setFontSize(size) {
    config.font_size = size;
    applyAppearance(config);
    send({ cmd: "save_config", config });
  }

  // Dropdown
  function hideDropdown() {
    document.getElementById("shell-dropdown").classList.add("hidden");
  }

  // Settings Modal
  function populateSettingsForm(cfg) {
    document.getElementById("cfg-language").value = cfg.language;
    document.getElementById("cfg-default-shell").value = cfg.default_shell;
    document.getElementById("cfg-startup-dir").value = cfg.startup_dir || "";
    document.getElementById("cfg-hotkey").value = cfg.global_hotkey || "Alt+T";
    document.getElementById("cfg-hide-tray").checked = !!cfg.hide_to_tray_on_close;
    document.getElementById("cfg-custom-prompt").checked = !!cfg.custom_prompt;
    document.getElementById("cfg-copy-select").checked = !!cfg.copy_on_select;

    document.getElementById("cfg-tint").value = cfg.tint_color || "#18181c";
    document.getElementById("cfg-theme").value = cfg.theme || "velvet_dark";

    document.getElementById("cfg-font-family").value = cfg.font_family;
    document.getElementById("cfg-font-size").value = cfg.font_size;
    document.getElementById("val-font-size").textContent = cfg.font_size + "px";
    document.getElementById("cfg-line-height").value = cfg.line_height;
    document.getElementById("val-line-height").textContent = Number(cfg.line_height).toFixed(2);
    document.getElementById("cfg-cursor-style").value = cfg.cursor_style || "block";
    document.getElementById("cfg-cursor-blink").checked = !!cfg.cursor_blink;
    document.getElementById("cfg-scrollback").value = cfg.scrollback || 10000;

    document.getElementById("sc-hotkey-display").textContent = cfg.global_hotkey || "Alt+T";
    document.getElementById("config-path-text").textContent = configPath;
  }

  function readSettingsForm() {
    return {
      ...config,
      language: document.getElementById("cfg-language").value,
      default_shell: document.getElementById("cfg-default-shell").value,
      startup_dir: document.getElementById("cfg-startup-dir").value.trim(),
      global_hotkey: document.getElementById("cfg-hotkey").value,
      hide_to_tray_on_close: document.getElementById("cfg-hide-tray").checked,
      custom_prompt: document.getElementById("cfg-custom-prompt").checked,
      copy_on_select: document.getElementById("cfg-copy-select").checked,
      effect: "none",
      opacity: 1.0,
      tint_color: document.getElementById("cfg-tint").value,
      theme: document.getElementById("cfg-theme").value,
      font_family: document.getElementById("cfg-font-family").value.trim() || "'Cascadia Code', monospace",
      font_size: parseInt(document.getElementById("cfg-font-size").value, 10) || 14,
      line_height: parseFloat(document.getElementById("cfg-line-height").value) || 1.25,
      cursor_style: document.getElementById("cfg-cursor-style").value,
      cursor_blink: document.getElementById("cfg-cursor-blink").checked,
      scrollback: parseInt(document.getElementById("cfg-scrollback").value, 10) || 10000
    };
  }

  function openSettings() {
    hideDropdown();
    populateSettingsForm(config);
    document.getElementById("settings-overlay").classList.remove("hidden");
  }

  function closeSettings() {
    document.getElementById("settings-overlay").classList.add("hidden");
    const cur = tabs.get(activeTabId);
    if (cur) cur.term.focus();
  }

  function toggleSettings() {
    const overlay = document.getElementById("settings-overlay");
    if (overlay.classList.contains("hidden")) openSettings();
    else closeSettings();
  }

  // Receive events from Rust backend
  window.__velotermReceive = (eventName, payload) => {
    switch (eventName) {
      case "init_data":
        config = payload.config;
        shells = payload.shells || [];
        userDir = payload.user_dir || "C:\\Users";
        configPath = payload.config_path || "";
        document.getElementById("title-cwd").textContent = userDir;
        applyLanguage();
        applyAppearance(config);
        if (tabs.size === 0) {
          createTab(config.default_shell || "pwsh");
        }
        break;

      case "tab_spawned": {
        const tab = tabs.get(payload.tab_id);
        if (tab) {
          tab.shellId = payload.shell_id;
          tab.cwd = payload.cwd;
          renderTabs();
          if (activeTabId === tab.id) {
            tab.term.focus();
          }
        }
        break;
      }

      case "pty_output": {
        const tab = tabs.get(payload.tab_id);
        if (tab && payload.data_b64) {
          const bin = atob(payload.data_b64);
          const bytes = new Uint8Array(bin.length);
          for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
          const text = tab.decoder.decode(bytes, { stream: true });
          tab.term.write(text);
        }
        break;
      }

      case "pty_exit":
        closeTab(payload.tab_id);
        break;

      case "clipboard_data": {
        const resolver = clipboardResolvers.get(payload.req_id);
        if (resolver) {
          clipboardResolvers.delete(payload.req_id);
          resolver(payload.text || "");
        }
        break;
      }

      case "config_saved":
        config = payload.config;
        applyLanguage();
        applyAppearance(config);
        break;

      case "new_tab":
        createTab(payload.shell_id || (config && config.default_shell) || "pwsh");
        break;

      case "open_settings":
        openSettings();
        break;

      case "focus_terminal": {
        const cur = tabs.get(activeTabId);
        if (cur) cur.term.focus();
        break;
      }
    }
  };

  // Wire UI controls
  document.getElementById("titlebar-drag").addEventListener("mousedown", (e) => {
    if (e.button === 0) {
      if (e.detail === 2) send({ cmd: "window_toggle_maximize" });
      else send({ cmd: "window_drag" });
    }
  });

  document.getElementById("btn-maximize").addEventListener("click", () => send({ cmd: "window_toggle_maximize" }));
  document.getElementById("btn-minimize").addEventListener("click", () => send({ cmd: "window_minimize" }));
  document.getElementById("btn-close").addEventListener("click", () => send({ cmd: "window_close" }));

  document.getElementById("btn-new-tab").addEventListener("click", () => createTab(config.default_shell));
  document.getElementById("btn-settings").addEventListener("click", toggleSettings);
  document.getElementById("dropdown-open-settings").addEventListener("click", openSettings);

  document.getElementById("btn-shell-menu").addEventListener("click", (e) => {
    e.stopPropagation();
    document.getElementById("shell-dropdown").classList.toggle("hidden");
  });

  document.addEventListener("click", (e) => {
    const dd = document.getElementById("shell-dropdown");
    if (!dd.contains(e.target) && e.target.id !== "btn-shell-menu") {
      hideDropdown();
    }
  });

  // Global capture-phase key handler (runs BEFORE xterm.js so Alt+. and Alt+-/= ALWAYS work)
  window.addEventListener("keydown", (e) => {
    if (e.altKey && !e.ctrlKey && (e.code === "Period" || e.key === ".")) {
      e.preventDefault();
      e.stopPropagation();
      toggleSettings();
      return;
    }
    if (e.altKey && !e.ctrlKey && (e.code === "Equal" || e.code === "NumpadAdd" || e.key === "=" || e.key === "+")) {
      e.preventDefault();
      e.stopPropagation();
      adjustFontSize(1);
      return;
    }
    if (e.altKey && !e.ctrlKey && (e.code === "Minus" || e.code === "NumpadSubtract" || e.key === "-")) {
      e.preventDefault();
      e.stopPropagation();
      adjustFontSize(-1);
      return;
    }
    if (e.altKey && !e.ctrlKey && (e.code === "Digit0" || e.code === "Numpad0" || e.key === "0")) {
      e.preventDefault();
      e.stopPropagation();
      setFontSize(14);
      return;
    }
    if (e.key === "Escape" && !document.getElementById("settings-overlay").classList.contains("hidden")) {
      e.preventDefault();
      closeSettings();
    }
  }, true);

  // Settings Navigation
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
      document.querySelectorAll(".settings-pane").forEach((p) => p.classList.remove("active"));
      btn.classList.add("active");
      const target = btn.getAttribute("data-tab");
      document.querySelector(`.settings-pane[data-pane="${target}"]`).classList.add("active");
      document.getElementById("settings-section-title").textContent = btn.textContent;
    });
  });

  document.getElementById("btn-close-settings").addEventListener("click", closeSettings);
  document.getElementById("settings-overlay").addEventListener("click", (e) => {
    if (e.target.id === "settings-overlay") closeSettings();
  });

  // Live preview sliders & chips
  document.getElementById("cfg-tint").addEventListener("input", () => applyAppearance(readSettingsForm()));
  document.getElementById("cfg-theme").addEventListener("change", () => applyAppearance(readSettingsForm()));
  document.getElementById("cfg-font-size").addEventListener("input", (e) => {
    document.getElementById("val-font-size").textContent = e.target.value + "px";
    applyAppearance(readSettingsForm());
  });
  document.getElementById("cfg-line-height").addEventListener("input", (e) => {
    document.getElementById("val-line-height").textContent = Number(e.target.value).toFixed(2);
    applyAppearance(readSettingsForm());
  });
  document.getElementById("cfg-language").addEventListener("change", () => {
    config.language = document.getElementById("cfg-language").value;
    applyLanguage();
  });

  document.querySelectorAll(".chip").forEach((chip) => {
    chip.addEventListener("click", () => {
      document.getElementById("cfg-font-family").value = chip.getAttribute("data-font");
      applyAppearance(readSettingsForm());
    });
  });

  document.getElementById("btn-save-settings").addEventListener("click", () => {
    const nextCfg = readSettingsForm();
    config = nextCfg;
    applyLanguage();
    applyAppearance(config);
    send({ cmd: "save_config", config: nextCfg });
    closeSettings();
  });

  document.getElementById("btn-reset-settings").addEventListener("click", () => {
    const defaults = {
      language: config.language || "vi",
      default_shell: "pwsh",
      startup_dir: "",
      effect: "none",
      opacity: 1.0,
      tint_color: "#18181c",
      font_family: "'Cascadia Code', 'JetBrains Mono', 'Consolas', 'Courier New', monospace",
      font_size: 14,
      line_height: 1.25,
      cursor_style: "block",
      cursor_blink: true,
      theme: "velvet_dark",
      global_hotkey: "Alt+T",
      hide_to_tray_on_close: true,
      copy_on_select: false,
      custom_prompt: true,
      scrollback: 10000
    };
    config = defaults;
    populateSettingsForm(config);
    applyLanguage();
    applyAppearance(config);
    send({ cmd: "save_config", config });
  });

  // ResizeObserver for smooth ConPTY resize
  const ro = new ResizeObserver(() => {
    const cur = tabs.get(activeTabId);
    if (cur) fitTab(cur);
  });
  ro.observe(document.getElementById("terminal-container"));

  // Kick off initialization
  send({ cmd: "init" });
})();
