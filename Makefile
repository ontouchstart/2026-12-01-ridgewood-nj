test:
	docker compose run --rm cargo bash -c 'cd /home/ridgewood_marketing_api && cargo test'
run:
	docker compose run --rm cargo bash -c 'cd /home/ridgewood_marketing_api && cargo run'
versions:
	docker compose run --rm cargo rustc --version
	docker compose run --rm cargo cargo --version
dev:
	docker compose run --rm cargo bash
build:
	docker compose build
