
(() => {
    const i18n = window.EwtI18n;
    const NOTIF_API = "/api/v1/notifications";

    if (!i18n) {
        throw new Error("EwtI18n must be loaded before header.js");
    }

    const isAr = () => i18n.getLang() === "ar";

    function getStoredUser() {
        try {
            const raw = localStorage.getItem("ewt_user");
            return raw ? JSON.parse(raw) : null;
        } catch {
            return null;
        }
    }

    function getCurrentUserId() {
        const user = getStoredUser();

        if (user?.user_id) return Number(user.user_id);
        if (user?.id) return Number(user.id);

        const token = localStorage.getItem("ewt_token") || "";
        const match = token.match(/^ewt_session_(\d+)_/);

        return match ? Number(match[1]) : null;
    }

    function getHeaders() {
        const headers = {
            "Content-Type": "application/json"
        };

        const token = localStorage.getItem("ewt_token");

        if (token) {
            headers.Authorization = `Bearer ${token}`;
        }

        return headers;
    }

    function createNotifications() {
        const wrapper = document.createElement("div");
        wrapper.className = "ewt-notification-wrapper";

        const button = document.createElement("button");
        button.type = "button";
        button.className = "ewt-notification-button";
        button.setAttribute("aria-label", isAr() ? "الإشعارات" : "Notifications");
        button.setAttribute("aria-expanded", "false");

        button.innerHTML = `
            <span aria-hidden="true">♧</span>
            <span class="ewt-notification-count" hidden>0</span>
        `;

        const dropdown = document.createElement("div");
        dropdown.className = "ewt-notification-dropdown";
        dropdown.hidden = true;

        const heading = document.createElement("div");
        heading.className = "ewt-notification-heading";
        heading.textContent = isAr() ? "الإشعارات" : "Notifications";

        const list = document.createElement("div");
        list.className = "ewt-notification-items";

        dropdown.append(heading, list);
        wrapper.append(button, dropdown);

        let notifications = [];

        function render() {
            const unread = notifications.filter(n => !n.is_read).length;

            const count = button.querySelector(".ewt-notification-count");
            count.textContent = unread > 99 ? "99+" : String(unread);
            count.hidden = unread === 0;

            list.replaceChildren();

            if (!notifications.length) {
                const empty = document.createElement("div");
                empty.className = "ewt-notification-empty";
                empty.textContent = isAr()
                    ? "لا توجد إشعارات."
                    : "No notifications yet.";

                list.appendChild(empty);
                return;
            }

            notifications.forEach(notification => {
                const item = document.createElement("div");
                item.className = `ewt-notification-item${notification.is_read ? "" : " unread"}`;

                const content = document.createElement("div");
                content.className = "ewt-notification-content";

                const title = document.createElement("strong");
                title.textContent = `${isAr() ? "المهمة" : "Task"} #${notification.task_id}`;

                const message = document.createElement("p");
                message.textContent = notification.message || "";

                content.append(title, message);
                item.appendChild(content);

                if (!notification.is_read) {
                    const markButton = document.createElement("button");
                    markButton.type = "button";
                    markButton.className = "ewt-notification-mark";
                    markButton.textContent = isAr() ? "تمت القراءة" : "Mark read";

                    markButton.addEventListener("click", async () => {
                        markButton.disabled = true;

                        try {
                            const response = await fetch(
                                `${NOTIF_API}/${notification.id}/read`,
                                {
                                    method: "PATCH",
                                    headers: getHeaders()
                                }
                            );

                            if (!response.ok) {
                                throw new Error("Unable to mark notification as read.");
                            }

                            notification.is_read = true;
                            render();
                        } catch (error) {
                            markButton.disabled = false;
                            console.error(error);
                        }
                    });

                    item.appendChild(markButton);
                }

                list.appendChild(item);
            });
        }

        async function loadNotifications() {
            try {
                const response = await fetch(NOTIF_API, {
                    headers: getHeaders()
                });

                if (!response.ok) return;

                notifications = await response.json();
                render();
            } catch (error) {
                console.error("Notification loading failed:", error);
            }
        }

        button.addEventListener("click", async () => {
            const opening = dropdown.hidden;

            dropdown.hidden = !opening;
            button.setAttribute("aria-expanded", String(opening));

            if (opening) {
                await loadNotifications();
            }
        });

        document.addEventListener("click", event => {
            if (!wrapper.contains(event.target)) {
                dropdown.hidden = true;
                button.setAttribute("aria-expanded", "false");
            }
        });

        loadNotifications();

        return wrapper;
    }

    function mountHeader(container, options = {}) {
        const user = getStoredUser();
        const userId = getCurrentUserId();
        const token = localStorage.getItem("ewt_token");
        const loggedIn = Boolean(token || user || userId);

        const displayName =
            user?.name?.trim() ||
            (userId ? `#${userId}` : (isAr() ? "عضو" : "Member"));

        const greeting = options.showGreeting === false
            ? (options.title || "")
            : loggedIn
                ? `${i18n.t("hi")} ${displayName}`
                : (isAr() ? "مرحباً بك" : "Hi there");

        const subtitle = options.subtitle || "";

        const pillText = loggedIn
            ? (user?.email ? `${displayName} · ${user.email}` : displayName)
            : i18n.t("guest");

        container.replaceChildren();

        const header = document.createElement("header");
        header.className = "ewt-page-header";

        const left = document.createElement("div");
        left.className = "ewt-header-info";

        const title = document.createElement("h1");
        title.className = "ewt-page-title";
        title.textContent = greeting;

        left.appendChild(title);

        if (subtitle) {
            const description = document.createElement("p");
            description.className = "ewt-page-subtitle";
            description.textContent = subtitle;
            left.appendChild(description);
        }

        const right = document.createElement("div");
        right.className = "ewt-header-actions";

        if (loggedIn) {
            right.appendChild(createNotifications());
        }

        const pill = document.createElement("span");
        pill.className = `user-pill${loggedIn ? "" : " guest"}`;
        pill.textContent = pillText;
        right.appendChild(pill);

        if (!loggedIn) {
            const loginLink = document.createElement("a");
            loginLink.className = "btn btn-secondary btn-sm";
            loginLink.href = "/login";
            loginLink.textContent = i18n.t("signIn");
            right.appendChild(loginLink);
        }

        if (options.primaryAction) {
            const btn = document.createElement("button");
            btn.type = "button";
            btn.className = "btn-primary";
            btn.id = options.primaryAction.id || "ewt-primary-action";
            btn.textContent = options.primaryAction.label;

            if (typeof options.primaryAction.onClick === "function") {
                btn.addEventListener("click", options.primaryAction.onClick);
            }

            right.appendChild(btn);
        }

        header.append(left, right);
        container.appendChild(header);
    }

    window.EwtPartials = Object.freeze({
        ...(window.EwtPartials || {}),
        mountHeader,
        getCurrentUserId,
        getStoredUser
    });
})();
