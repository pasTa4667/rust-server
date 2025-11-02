dev:
	systemfd --no-pid -s http::3232 -- cargo watch -x 'run'
dev-w:
	cargo watch -x run