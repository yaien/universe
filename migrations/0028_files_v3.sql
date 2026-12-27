pragma foreign_keys = off;;

alter table files rename to files_old;

create table files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    organization_id INTEGER NOT NULL,
    name VARCHAR,
    preset VARCHAR,
    created_at DATETIME default CURRENT_TIMESTAMP,
    updated_at DATETIME default CURRENT_TIMESTAMP,
    scope VARCHAR,

    FOREIGN KEY(organization_id) REFERENCES organizations(id) ON DELETE CASCADE,
    UNIQUE (organization_id, name)
);

insert into files select * from files_old;

drop table files_old;

pragma foreign_keys = on;
