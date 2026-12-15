# EliteWorkTracker

Multi-language (`EN` / `AR` with `RTL` support) role-based task and project follow-up system built with **Rust (Axum, SQLx, Argon2)**, **PostgreSQL**, and a responsive dark-themed web frontend.

## Features

- **Multi-Page Navigation (`public/sidebar.js`)**: Dedicated pages for **Projects** (`/projects`), **Tasks** (`/tasks`), **Users & Hierarchy** (`/users`), **Roles & Permissions** (`/roles`), and **Sign In** (`/login`), with dynamic session greeting (`Hi <User>`) and `Logout`.
- **Bilingual UI & RTL Support (`public/i18n.js`)**: Instant toggle between English (`ltr`) and Arabic (`rtl`), saved in `localStorage`.
- **Enum-Backed Task States (`public/enums.js` & Rust `TaskStatus`)**: Avoids hardcoded status strings across badges, filters, and API requests (`todo`, `in_progress`, `pending_review`, `closed`).
- **Task Assignment & Hierarchy**: Assign tasks to **Self ("Assign to Me")** or team/employee users, backed by reporting hierarchy (`manager_id`) and bulk manager assignment.
- **Proof Submission & Review Loop**: Submit completion evidence (image + note) to move a task into `pending_review`; approve & close (`closed`) or reject (return to `in_progress` with a note).
- **Direct Manager Notifications**: Task updates and proof/review actions notify the assignee's direct manager with read/unread tracking.
- **Modular RBAC**: Roles mapped to granular `<module>.<action>` permissions (`projects.*`, `tasks.*`, `users.*`, `roles.*`, `evidence.*`).

## Project Structure

```text
├── migrations/          # SQLx database migrations
├── public/
│   ├── enums.js         # Frontend status & decision enums
│   ├── i18n.js          # EN / AR translations & RTL/LTR switcher
│   ├── sidebar.js       # Shared responsive sidebar & auth controls
│   ├── projects.html    # Projects listing & creation
│   ├── tasks.html       # Tasks CRUD, assignee selection, proof/review & notifications
│   ├── users.html       # Users, role assignment & bulk manager assignment
│   ├── roles.html       # Roles & module CRUD permission matrix
│   └── login.html       # Login page
└── src/
    ├── main.rs          # Axum router, static files, DB pool & migrations
    ├── auth/            # Password hashing & RBAC checks
    └── modules/         # Domain modules (users, roles, projects, tasks, notifications)
