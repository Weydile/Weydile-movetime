-- Run in the Supabase SQL Editor. Add movetime to Data API > Exposed schemas.
begin;
create schema if not exists movetime;
revoke all on schema movetime from public, anon;
grant usage on schema movetime to authenticated;

create table if not exists movetime.entries (
  user_id uuid not null default auth.uid() references auth.users(id) on delete cascade,
  id uuid not null,
  time bigint not null check (time between 0 and 8640000000000000),
  skipped boolean not null default false,
  name text not null check (length(name) <= 180),
  reps integer not null check (reps between 0 and 9999),
  seconds integer not null check (seconds >= 0),
  note text not null check (length(note) <= 200),
  primary key (user_id, id)
);
alter table movetime.entries enable row level security;
revoke all on movetime.entries from public, anon, authenticated;
grant select, insert on movetime.entries to authenticated;
drop policy if exists read_own on movetime.entries;
create policy read_own on movetime.entries for select to authenticated
  using (user_id = (select auth.uid()));
drop policy if exists add_own on movetime.entries;
create policy add_own on movetime.entries for insert to authenticated
  with check (user_id = (select auth.uid()));
notify pgrst, 'reload schema';
commit;
