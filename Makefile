dev-w:
	systemfd --no-pid -s http::3232 -- cargo watch -x 'run'
dev:
	cargo watch -x run