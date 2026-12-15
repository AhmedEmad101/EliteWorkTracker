INSERT INTO roles (name, guard_name) VALUES
                                         ('admin', 'web'),
                                         ('manager', 'web'),
                                         ('member', 'web')
    ON CONFLICT (name) DO NOTHING;

INSERT INTO permissions (name, guard_name) VALUES
                                               ('projects.view', 'web'),
                                               ('projects.create', 'web'),
                                               ('projects.update', 'web'),
                                               ('projects.delete', 'web'),
                                               ('tasks.view', 'web'),
                                               ('tasks.create', 'web'),
                                               ('tasks.update', 'web'),
                                               ('tasks.delete', 'web')
    ON CONFLICT (name) DO NOTHING;

-- Admin gets all permissions
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r CROSS JOIN permissions p WHERE r.name = 'admin'
    ON CONFLICT DO NOTHING;

-- Manager gets project & task read/write
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p
                                    ON p.name IN ('projects.view', 'projects.create', 'projects.update', 'tasks.view', 'tasks.create', 'tasks.update')
WHERE r.name = 'manager'
    ON CONFLICT DO NOTHING;

-- Member gets view + task create/update
INSERT INTO role_has_permissions (role_id, permission_id)
SELECT r.id, p.id FROM roles r JOIN permissions p
                                    ON p.name IN ('projects.view', 'tasks.view', 'tasks.create', 'tasks.update')
WHERE r.name = 'member'
    ON CONFLICT DO NOTHING;