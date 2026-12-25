#!/usr/bin/env bash
# Inisialisasi PostgreSQL LOKAL (Docker) untuk KAKI LIMA. Hanya berjalan sekali, saat volume kosong.
#
# - kakilima_app : role aplikasi, hak minimal (mengikuti PLAN-01 D04): NOSUPERUSER NOCREATEDB
#                  NOCREATEROLE, pemilik database `kakilima`, CONNECT dicabut dari PUBLIC.
# - kakilima_test: role KHUSUS UJI LOKAL. Perlu CREATEDB karena `refresh_database` (cargo test)
#                  membuat salinan database bernomor (kakilima_test_1, ...). Tidak ada di server.
#
# Password datang dari variabel lingkungan container (berasal dari `.env`), tidak pernah dicetak.
set -euo pipefail

psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" \
  -v app_password="$KAKILIMA_APP_PASSWORD" \
  -v test_password="$KAKILIMA_TEST_PASSWORD" <<'EOSQL'
CREATE ROLE kakilima_app LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  PASSWORD :'app_password';
CREATE DATABASE kakilima OWNER kakilima_app ENCODING 'UTF8' TEMPLATE template0;
REVOKE CONNECT ON DATABASE kakilima FROM PUBLIC;
GRANT CONNECT ON DATABASE kakilima TO kakilima_app;
ALTER ROLE kakilima_app SET timezone TO 'UTC';

CREATE ROLE kakilima_test LOGIN NOSUPERUSER CREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS
  PASSWORD :'test_password';
CREATE DATABASE kakilima_test OWNER kakilima_test ENCODING 'UTF8' TEMPLATE template0;
REVOKE CONNECT ON DATABASE kakilima_test FROM PUBLIC;
GRANT CONNECT ON DATABASE kakilima_test TO kakilima_test;
ALTER ROLE kakilima_test SET timezone TO 'UTC';
EOSQL
