(() => {
    const i18n = window.EwtI18n || {
        t: (k) => k,
        getLang: () => "en",
        toggleLang: () => {}
    };

    const hasSession = () => Boolean(localStorage.getItem("ewt_token") || localStorage.getItem("ewt_user"));

    const clearSession = () => {
        ["ewt_token", "ewt_user", "token", "auth_token", "access_token"].forEach((k) => {
            localStorage.removeItem(k);
            sessionStorage.removeItem(k);
        });
    };

    const style = document.createElement("style");
    style.textContent = `
    .ewt-shell { display: flex; min-height: 100vh; }
    .ewt-sidebar {
      width: 252px;
      flex-shrink: 0;
      background: #0f172a;
      border-inline-end: 1px solid #283548;
      padding: 1.25rem 0.9rem;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      gap: 1.5rem;
    }
    .ewt-brand {
      display: flex;
      align-items: center;
      gap: 0.6rem;
      font-weight: 700;
      font-size: 1rem;
      color: #f1f5f9;
      text-decoration: none;
      padding: 0.25rem 0.5rem;
      margin-bottom: 1rem;
    }
    .ewt-brand-dot {
      width: 10px;
      height: 10px;
      border-radius: 50%;
      background: #10b981;
      box-shadow: 0 0 10px #10b981;
    }
    .ewt-nav { display: flex; flex-direction: column; gap: 0.35rem; }
    .ewt-nav-link {
      display: flex;
      flex-direction: column;
      padding: 0.65rem 0.75rem;
      border-radius: 10px;
      text-decoration: none;
      color: #cbd5e1;
      border: 1px solid transparent;
      transition: background 0.15s ease, border-color 0.15s ease;
    }
    .ewt-nav-link:hover { background: #1e293b; color: #f8fafc; }
    .ewt-nav-link.active {
      background: rgba(16, 185, 129, 0.14);
      border-color: rgba(16, 185, 129, 0.4);
      color: #a7f3d0;
    }
    .ewt-nav-title { font-weight: 600; font-size: 0.9rem; }
    .ewt-nav-meta { font-size: 0.75rem; color: #94a3b8; margin-top: 0.1rem; }
    .ewt-util-btn {
      width: 100%;
      text-align: start;
      background: #1e293b;
      color: #f1f5f9;
      border: 1px solid #283548;
      border-radius: 10px;
      padding: 0.55rem 0.75rem;
      font-family: inherit;
      font-size: 0.85rem;
      font-weight: 600;
      cursor: pointer;
      margin-bottom: 0.5rem;
    }
    .ewt-util-btn:hover { border-color: #10b981; }
    .ewt-auth-btn {
      width: 100%;
      text-align: start;
      background: rgba(248, 113, 113, 0.12);
      color: #fecaca;
      border: 1px solid rgba(248, 113, 113, 0.32);
      border-radius: 10px;
      padding: 0.6rem 0.75rem;
      font-family: inherit;
      font-size: 0.88rem;
      font-weight: 600;
      cursor: pointer;
      margin-bottom: 0.6rem;
      display: block;
      text-decoration: none;
    }
    .ewt-main-col { flex: 1; min-width: 0; display: flex; flex-direction: column; }
    .ewt-mobile-bar {
      display: none;
      padding: 0.75rem 1rem;
      background: #111827;
      border-bottom: 1px solid #283548;
      align-items: center;
      justify-content: space-between;
    }
    .ewt-menu-btn {
      background: #1e293b;
      color: #f1f5f9;
      border: 1px solid #283548;
      border-radius: 8px;
      padding: 0.4rem 0.7rem;
      font-size: 0.85rem;
      font-weight: 600;
      cursor: pointer;
    }
    @media (max-width: 820px) {
      .ewt-mobile-bar { display: flex; }
      .ewt-sidebar {
        position: fixed;
        top: 0;
        bottom: 0;
        inset-inline-start: 0;
        z-index: 40;
        transform: translateX(var(--ewt-slide, -100%));
        transition: transform 0.2s ease;
      }
      html[dir="rtl"] .ewt-sidebar { --ewt-slide: 100%; }
      .ewt-sidebar.open { transform: translateX(0); }
    }
  `;
    document.head.appendChild(style);

    const shell = document.createElement("div");
    shell.className = "ewt-shell";

    const sidebar = document.createElement("aside");
    sidebar.className = "ewt-sidebar";
    sidebar.id = "ewt-sidebar";

    const topBlock = document.createElement("div");
    const navEl = document.createElement("nav");
    navEl.className = "ewt-nav";
    navEl.setAttribute("aria-label", "Primary Navigation");

    const bottomBlock = document.createElement("div");
    const langBtn = document.createElement("button");
    langBtn.type = "button";
    langBtn.className = "ewt-util-btn";
    langBtn.id = "ewt-lang-btn";
    langBtn.addEventListener("click", () => {
        i18n.toggleLang();
        window.location.reload();
    });

    const authSlot = document.createElement("div");
    authSlot.id = "ewt-auth-slot";

    const footerMeta = document.createElement("div");
    footerMeta.style.cssText = "font-size: 0.75rem; color: #64748b; padding: 0 0.25rem;";
    footerMeta.textContent = "Axum · SQLx · RBAC";

    bottomBlock.appendChild(langBtn);
    bottomBlock.appendChild(authSlot);
    bottomBlock.appendChild(footerMeta);

    const brandLink = document.createElement("a");
    brandLink.className = "ewt-brand";
    brandLink.href = "/dashboard";
    brandLink.innerHTML = `<span class="ewt-brand-dot"></span><span id="ewt-brand-text"></span>`;

    topBlock.appendChild(brandLink);
    topBlock.appendChild(navEl);
    sidebar.appendChild(topBlock);
    sidebar.appendChild(bottomBlock);

    const mobileBar = document.createElement("div");
    mobileBar.className = "ewt-mobile-bar";
    mobileBar.innerHTML = `
    <span style="font-weight: 700; font-size: 0.95rem;">${i18n.t("brand")}</span>
    <button class="ewt-menu-btn" id="ewt-menu-toggle" type="button">Menu</button>
  `;

    const mainCol = document.createElement("div");
    mainCol.className = "ewt-main-col";
    mainCol.appendChild(mobileBar);

    const existingChildren = [...document.body.childNodes].filter((n) => n !== style);
    for (const node of existingChildren) {
        mainCol.appendChild(node);
    }

    shell.appendChild(sidebar);
    shell.appendChild(mainCol);
    document.body.prepend(shell);

    function renderNav() {
        const path = window.location.pathname;
        document.getElementById("ewt-brand-text").textContent = i18n.t("brand");
        langBtn.textContent = `🌐 ${i18n.t("langToggle")}`;

        const isAr = i18n.getLang() === "ar";
        const dashboardLabel = i18n.t("dashboard") !== "dashboard"
            ? i18n.t("dashboard")
            : (isAr ? "لوحة التحكم" : "My Dashboard");
        const dashboardMeta = i18n.t("dashboardMeta") !== "dashboardMeta"
            ? i18n.t("dashboardMeta")
            : (isAr ? "إحصائيات ورسوم بيانية" : "Charts & Analytics");

        const items = [
            {
                href: "/dashboard",
                label: dashboardLabel,
                meta: dashboardMeta,
                match: (p) => p.startsWith("/dashboard")
            },
            {
                href: "/projects",
                label: i18n.t("projects"),
                meta: i18n.t("projectsMeta"),
                match: (p) => p === "/" || p.startsWith("/projects")
            },
            {
                href: "/tasks",
                label: i18n.t("tasks"),
                meta: i18n.t("tasksMeta"),
                match: (p) => p.startsWith("/tasks")
            },
            {
                href: "/users",
                label: i18n.t("users"),
                meta: i18n.t("usersMeta"),
                match: (p) => p.startsWith("/users")
            },
            {
                href: "/roles",
                label: i18n.t("roles"),
                meta: i18n.t("rolesMeta"),
                match: (p) => p.startsWith("/roles")
            }
        ];

        navEl.innerHTML = items
            .map((item) => {
                const active = item.match(path) ? " active" : "";
                return `
          <a class="ewt-nav-link${active}" href="${item.href}">
            <span class="ewt-nav-title">${item.label}</span>
            <span class="ewt-nav-meta">${item.meta}</span>
          </a>
        `;
            })
            .join("");

        if (hasSession()) {
            authSlot.innerHTML = `<button type="button" class="ewt-auth-btn" id="ewt-logout-btn">${i18n.t("logout")}</button>`;
            document.getElementById("ewt-logout-btn")?.addEventListener("click", () => {
                clearSession();
                window.location.href = "/login";
            });
        } else {
            authSlot.innerHTML = `<a class="ewt-auth-btn" style="background:#1e293b;color:#f1f5f9;border-color:#283548;" href="/login">${i18n.t("signIn")}</a>`;
        }
    }

    renderNav();

    document.getElementById("ewt-menu-toggle")?.addEventListener("click", () => {
        sidebar.classList.toggle("open");
    });
})();