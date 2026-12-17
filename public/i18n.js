
(() => {
    "use strict";

    const STORAGE_KEY = "ewt_lang";

    const translations = {
        en: {
            brand: "EliteWorkTracker",

            projects: "Projects",
            projectsMeta: "Project Management",

            tasks: "Tasks",
            tasksMeta: "Task Management",

            users: "Users",
            usersMeta: "User Management",

            roles: "Roles",
            rolesMeta: "Roles & Permissions",

            langToggle: "العربية",
            logout: "Logout",
            signIn: "Sign In",
            newProject: "+ Create Project",

            newTask: "+ Create Task",
            dashboard: "My Dashboard",
            dashboardMeta: "Charts & Analytics",
            refresh: "Refresh",
            search: "Search..."
        },

        ar: {
            brand: "إيليت وورك تراكر",

            projects: "المشاريع",
            projectsMeta: "إدارة المشاريع",

            tasks: "المهام",
            tasksMeta: "إدارة المهام",

            users: "المستخدمون",
            usersMeta: "إدارة المستخدمين",

            roles: "الأدوار",
            rolesMeta: "الأدوار والصلاحيات",

            langToggle: "English",
            logout: "تسجيل الخروج",
            signIn: "تسجيل الدخول",
            newProject: "+ إنشاء مشروع",

            newTask: "+ إنشاء مهمة",
            dashboard: "لوحة التحكم",
            dashboardMeta: "الرسوم البيانية والتحليلات",
            refresh: "تحديث",
            search: "بحث..."
        }
    };

    function getLang() {
        const saved = localStorage.getItem(STORAGE_KEY);

        return saved === "ar" ? "ar" : "en";
    }

    function t(key) {
        const lang = getLang();

        return translations[lang][key]
            ?? translations.en[key]
            ?? key;
    }

    function toggleLang() {
        const nextLang = getLang() === "en" ? "ar" : "en";

        localStorage.setItem(STORAGE_KEY, nextLang);

        return nextLang;
    }

    function applyDirection(lang = getLang()) {
        const direction = lang === "ar" ? "rtl" : "ltr";

        document.documentElement.lang = lang;
        document.documentElement.dir = direction;
        document.body.dir = direction;
    }

    window.EwtI18n = Object.freeze({
        t,
        getLang,
        toggleLang,
        applyDirection
    });

})();
