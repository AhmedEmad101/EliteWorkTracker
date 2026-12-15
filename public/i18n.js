(() => {
    const dict = {
        en: {
            brand: "EliteWorkTracker",
            projects: "Projects",
            projectsMeta: "Sites & Workstreams",
            tasks: "Tasks",
            tasksMeta: "Follow-Up & Proof",
            users: "Users & Hierarchy",
            usersMeta: "Team & Bulk Manager",
            roles: "Roles & Permissions",
            rolesMeta: "Module CRUD Matrix",
            logout: "Logout",
            signIn: "Sign In",
            langToggle: "العربية",
            hi: "Hi",
            guest: "Guest",
            newProject: "+ New Project",
            newTask: "+ New Task",
            submitProof: "Submit Proof",
            approveClose: "Approve & Close",
            rejectReopen: "Reject → In Progress",
            notifications: "Manager Notifications"
        },
        ar: {
            brand: "إيليت وورك تراكر",
            projects: "المشاريع",
            projectsMeta: "المواقع ومسارات العمل",
            tasks: "المهام",
            tasksMeta: "المتابعة وإثبات التنفيذ",
            users: "المستخدمون والتسلسل",
            usersMeta: "الفريق وتعيين المدير",
            roles: "الأدوار والصلاحيات",
            rolesMeta: "مصفوفة صلاحيات الوحدات",
            logout: "تسجيل الخروج",
            signIn: "تسجيل الدخول",
            langToggle: "English",
            hi: "مرحباً",
            guest: "زائر",
            newProject: "+ مشروع جديد",
            newTask: "+ مهمة جديدة",
            submitProof: "إرسال إثبات الإنجاز",
            approveClose: "اعتماد وإغلاق المهمة",
            rejectReopen: "رفض ← قيد التنفيذ",
            notifications: "إشعارات المدير المباشر"
        }
    };

    function getLang() {
        return localStorage.getItem("ewt_lang") === "ar" ? "ar" : "en";
    }

    function applyDirection(lang) {
        document.documentElement.lang = lang;
        document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
    }

    function t(key) {
        const lang = getLang();
        return dict[lang]?.[key] ?? dict.en[key] ?? key;
    }

    function setLang(nextLang) {
        const lang = nextLang === "ar" ? "ar" : "en";
        localStorage.setItem("ewt_lang", lang);
        applyDirection(lang);
        window.dispatchEvent(new CustomEvent("ewt:lang-change", { detail: { lang } }));
    }

    function toggleLang() {
        setLang(getLang() === "en" ? "ar" : "en");
    }

    applyDirection(getLang());
    window.EwtI18n = { t, getLang, setLang, toggleLang };
})();