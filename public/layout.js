(() => {
    const i18n = window.EwtI18n || { t: (k) => k, getLang: () => "en", toggleLang: () => {} };
    const partials = window.EwtPartials || {};

    const hasSession = () => Boolean(localStorage.getItem("ewt_token") || localStorage.getItem("ewt_user"));

    const clearSession = () => {
        ["ewt_token", "ewt_user", "token", "auth_token", "access_token"].forEach((k) => {
            localStorage.removeItem(k);
            sessionStorage.removeItem(k);
        });
    };

    function buildSidebar() {
        const sidebar = document.createElement("aside");
        sidebar.className = "ewt-sidebar";
        sidebar.id = "ewt-sidebar";

        const topBlock = document.createElement("div");
        const brand = document.createElement("a");
        brand.className = "ewt-brand";
        brand.href = "/projects";
        brand.style.cssText =
            "display:flex;align-items:center;gap:0.6rem;font-weight:700;font-size:1rem;color:#f1f5f9;text-decoration:none;padding:0.25rem 0.5rem;margin-bottom:1rem;";
        brand.innerHTML = `<span style="width:10px;height:10px;border-radius:50%;background:#10b981;box-shadow:0 0 10px #10b981;"></span><span>${i18n.t("brand")}</span>`;

        const nav = document.createElement("nav");
        nav.className = "ewt-nav";
        nav.style.cssText = "display:flex;flex-direction:column;gap:0.35rem;";

        const path = window.location.pathname;
        const items = [
            { href: "/projects", label: i18n.t("projects"), meta: i18n.t("projectsMeta"), match: (p) => p === "/" || p.startsWith("/projects") },
            { href: "/tasks", label: i18n.t("tasks"), meta: i18n.t("tasksMeta"), match: (p) => p.startsWith("/tasks") },
            { href: "/users", label: i18n.t("users"), meta: i18n.t("usersMeta"), match: (p) => p.startsWith("/users") },
            { href: "/roles", label: i18n.t("roles"), meta: i18n.t("rolesMeta"), match: (p) => p.startsWith("/roles") }
        ];

        nav.innerHTML = items
            .map((item) => {
                const active = item.match(path);
                return `
          <a href="${item.href}" style="display:flex;flex-direction:column;padding:0.65rem 0.75rem;border-radius:10px;text-decoration:none;color:${active ? "#a7f3d0" : "#cbd5e1"};background:${active ? "rgba(16,185,129,0.14)" : "transparent"};border:1px solid ${active ? "rgba(16,185,129,0.4)" : "transparent"};">
            <span style="font-weight:600;font-size:0.9rem;">${item.label}</span>
            <span style="font-size:0.75rem;color:#94a3b8;margin-top:0.1rem;">${item.meta}</span>
          </a>
        `;
            })
            .join("");

        topBlock.appendChild(brand);
        topBlock.appendChild(nav);

        const bottomBlock = document.createElement("div");
        bottomBlock.style.cssText = "display:flex;flex-direction:column;gap:0.5rem;";

        const langBtn = document.createElement("button");
        langBtn.type = "button";
        langBtn.className = "btn-secondary";
        langBtn.textContent = `🌐 ${i18n.t("langToggle")}`;
        langBtn.addEventListener("click", () => {
            i18n.toggleLang();
            window.location.reload();
        });
        bottomBlock.appendChild(langBtn);

        if (hasSession()) {
            const logoutBtn = document.createElement("button");
            logoutBtn.type = "button";
            logoutBtn.className = "btn-secondary";
            logoutBtn.style.cssText = "background:rgba(248,113,113,0.12);color:#fecaca;border-color:rgba(248,113,113,0.32);";
            logoutBtn.textContent = i18n.t("logout");
            logoutBtn.addEventListener("click", () => {
                clearSession();
                window.location.href = "/login";
            });
            bottomBlock.appendChild(logoutBtn);
        } else {
            const loginLink = document.createElement("a");
            loginLink.className = "btn-secondary";
            loginLink.href = "/login";
            loginLink.textContent = i18n.t("signIn");
            bottomBlock.appendChild(loginLink);
        }

        const meta = document.createElement("div");
        meta.style.cssText = "font-size:0.75rem;color:#64748b;padding-inline:0.25rem;margin-top:0.25rem;";
        meta.textContent = "Axum · SQLx · RBAC";
        bottomBlock.appendChild(meta);

        sidebar.appendChild(topBlock);
        sidebar.appendChild(bottomBlock);
        return sidebar;
    }

    function initLayout(headerOptions = {}) {
        i18n.applyDirection(i18n.getLang());
        const shell = document.createElement("div");
        shell.className = "ewt-shell";

        const sidebar = buildSidebar();

        const mainCol = document.createElement("div");
        mainCol.className = "ewt-main-col";

        const mobileBar = document.createElement("div");
        mobileBar.className = "ewt-mobile-bar";
        mobileBar.innerHTML = `
      <span style="font-weight:700;font-size:0.95rem;">${i18n.t("brand")}</span>
      <button class="btn-secondary btn-sm" id="ewt-menu-toggle" type="button">Menu</button>
    `;

        const contentWrap = document.createElement("main");
        contentWrap.className = "ewt-content";

        const headerSlot = document.createElement("div");
        headerSlot.id = "ewt-header-slot";
        contentWrap.appendChild(headerSlot);

        const existingNodes = [...document.body.childNodes];
        for (const node of existingNodes) {
            contentWrap.appendChild(node);
        }

        const footerSlot = document.createElement("div");
        footerSlot.id = "ewt-footer-slot";

        mainCol.appendChild(mobileBar);
        mainCol.appendChild(contentWrap);
        mainCol.appendChild(footerSlot);

        shell.appendChild(sidebar);
        shell.appendChild(mainCol);
        document.body.prepend(shell);

        if (partials.mountHeader) partials.mountHeader(headerSlot, headerOptions);
        if (partials.mountFooter) partials.mountFooter(footerSlot);

        document.getElementById("ewt-menu-toggle")?.addEventListener("click", () => {
            sidebar.classList.toggle("open");
        });
    }

    window.EwtLayout = Object.freeze({ initLayout });
})();