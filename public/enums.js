(() => {
    const TaskStatus = Object.freeze({
        TODO: "todo",
        IN_PROGRESS: "in_progress",
        PENDING_REVIEW: "pending_review",
        CLOSED: "closed"
    });

    const EvidenceReviewStatus = Object.freeze({
        PENDING: "pending",
        APPROVED: "approved",
        REJECTED: "rejected"
    });

    const ReviewDecision = Object.freeze({
        APPROVE: "approve",
        REJECT: "reject"
    });

    const NotificationEvent = Object.freeze({
        CREATED: "created",
        UPDATED: "updated",
        PROOF_SUBMITTED: "proof_submitted",
        APPROVED: "approved",
        REJECTED: "rejected"
    });

    const TASK_STATUS_LABELS = Object.freeze({
        [TaskStatus.TODO]: { en: "To Do", ar: "قيد الانتظار" },
        [TaskStatus.IN_PROGRESS]: { en: "In Progress", ar: "قيد التنفيذ" },
        [TaskStatus.PENDING_REVIEW]: { en: "Pending Review", ar: "بانتظار المراجعة" },
        [TaskStatus.CLOSED]: { en: "Closed", ar: "مغلقة / معتمدة" }
    });

    const TASK_STATUS_CSS = Object.freeze({
        [TaskStatus.TODO]: "st-todo",
        [TaskStatus.IN_PROGRESS]: "st-in_progress",
        [TaskStatus.PENDING_REVIEW]: "st-pending_review",
        [TaskStatus.CLOSED]: "st-closed"
    });

    function getTaskStatusLabel(status, lang = "en") {
        const entry = TASK_STATUS_LABELS[status];
        if (!entry) return status || TaskStatus.TODO;
        return entry[lang] || entry.en;
    }

    function getTaskStatusClass(status) {
        return TASK_STATUS_CSS[status] || "st-todo";
    }

    window.EwtEnums = Object.freeze({
        TaskStatus,
        EvidenceReviewStatus,
        ReviewDecision,
        NotificationEvent,
        getTaskStatusLabel,
        getTaskStatusClass
    });
})();