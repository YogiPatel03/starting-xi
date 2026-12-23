.PHONY: schema psql

schema:
	docker compose exec -T db psql -U xi -d starting_xi < db/schema.sql

psql:
	docker compose exec db psql -U xi -d starting_xi
