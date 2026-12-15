INSERT INTO roles (name)
VALUES ('super_admin'), ('admin'), ('manager'), ('engineer')
    ON CONFLICT (name) DO NOTHING;

INSERT INTO permissions (name)
VALUES
    -- Users & Hierarchy module
    ('users.view'),
    ('users.create'),
    ('users.update'),
    ('users.delete'),
    ('users.assign_manager'),
    -- Roles & Permissions module
    ('roles.view'),
    ('roles.create'),
    ('roles.update'),
    ('roles.delete'),
    -- Projects module
    ('projects.view'),
    ('projects.create'),
    ('projects.update'),
    ('projects.delete'),
    -- Tasks module
    ('tasks.view'),
    ('tasks.create'),
    ('tasks.update'),
    ('tasks.delete'),
    ('tasks.upload_evidence'),
    -- Evidence module
    ('evidence.view'),
    ('evidence.create'),
    ('evidence.update'),
    ('evidence.delete')
    ON CONFLICT (name) DO NOTHING;

-- super_admin & admin receive all permissions
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
         CROSS JOIN permissions p
WHERE r.name IN ('super_admin', 'admin')
    ON CONFLICT DO NOTHING;

-- manager defaults: oversee users/hierarchy, manage projects & tasks, view/upload evidence
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
         JOIN permissions p ON p.name IN (
                                          'users.view', 'users.assign_manager',
                                          'projects.view', 'projects.create', 'projects.update',
                                          'tasks.view', 'tasks.create', 'tasks.update', 'tasks.upload_evidence',
                                          'evidence.view', 'evidence.create'
    )
WHERE r.name = 'manager'
    ON CONFLICT DO NOTHING;

-- engineer defaults: view projects, work on assigned tasks, upload completion evidence
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id
FROM roles r
         JOIN permissions p ON p.name IN (
                                          'projects.view',
                                          'tasks.view', 'tasks.update', 'tasks.upload_evidence',
                                          'evidence.view', 'evidence.create'
    )
WHERE r.name = 'engineer'
    ON CONFLICT DO NOTHING;