(() => {
    const i18n = window.EwtI18n || { getLang: () => "en" };

    function mountFooter(container) {
        const isAr = i18n.getLang() === "ar";
        container.innerHTML = "";
        const footer = document.createElement("footer");
        footer.className = "ewt-footer";
        footer.innerHTML = `
      <span>${isAr ? "إيليت وورك تراكر — إدارة المشاريع والمهام" : "EliteWorkTracker — Civil Engineering Task & Project Workflow"}</span>
      <span>Rust · Axum · SQLx · RBAC</span>
    `;
        container.appendChild(footer);
    }

    window.EwtPartials = Object.freeze({
        ...(window.EwtPartials || {}),
        mountFooter
    });
})();