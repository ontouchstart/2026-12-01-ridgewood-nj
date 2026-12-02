up:
	docker compose up -d

down:
	docker compose down

test:
	docker compose run --rm ridgewood_marketing_api cargo test -- --no-capture
	docker compose run --rm ridgewood_web_api cargo test -- --no-capture
	docker compose run --rm ridgewood_e2e_test cargo test -- --no-capture

curl-test: 
	curl -s http://localhost:3000/towns/ridgewood | jq .

ridgewood_marketing_api_dev:
	docker compose run --rm ridgewood_marketing_api bash

ridgewood_web_api_dev:
	docker compose run --rm ridgewood_web_api bash

ridgewood_e2e_test_dev:
	docker compose run --rm ridgewood_e2e_test bash

build:
	docker compose build

