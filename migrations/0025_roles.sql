alter table roles add column name varchar;
update roles set name = 'Admin';
