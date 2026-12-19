.PHONY: build up test down

ifdef BROKER_NETWORK
COMPOSE = docker compose -f compose.yaml -f build/compose.external.yaml
ifndef VM_AMQP_URL
$(error Set VM_AMQP_URL for the external broker)
endif
else
COMPOSE = docker compose --env-file .env --env-file .broker.env -f compose.yaml -f build/compose.local.yaml
BROKER_ENV = .broker.env
endif

up: $(BROKER_ENV)
	python3 -m build.guest.vm prepare all
	$(COMPOSE) run --rm --no-deps -T binaries
	python3 -m build.launcher start
	$(COMPOSE) up -d --wait --force-recreate controller

test: up
	python3 -m unittest discover -s tests/python
	$(COMPOSE) run --rm --no-deps -T test-controller
	python3 -m build.guest.vm check all

build:
	docker compose -f compose.yaml -f build/compose.yaml build firecracker
	python3 -m build.images all

down:
	$(COMPOSE) down
	python3 -m build.launcher stop

.broker.env:
	@umask 077 && python3 -c 'import secrets; print("LOCAL_BROKER_PASSWORD=" + secrets.token_hex(32))' > $@
