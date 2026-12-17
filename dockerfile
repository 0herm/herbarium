FROM oven/bun:alpine AS css
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY static/input.css static/input.css
COPY templates templates
RUN bunx tailwindcss -i static/input.css -o static/style.css --minify

FROM rust:alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /herbarium
COPY . .
COPY --from=css /app/static/style.css static/style.css
COPY --from=recipes . /herbarium-recipes
RUN cargo run --release -- /herbarium-recipes dist && chmod -R a+rX dist

FROM caddy:alpine
COPY --from=builder /herbarium/dist /srv
COPY <<'CADDY' /etc/caddy/Caddyfile
:3000 {
	root * /srv
	header {
		Content-Security-Policy "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'"
		X-Content-Type-Options nosniff
		X-Frame-Options DENY
		Referrer-Policy strict-origin-when-cross-origin
	}
	try_files {path} {path}.html
	file_server
	handle_errors {
		rewrite * /404.html
		file_server
	}
}
CADDY

USER nobody
EXPOSE 3000
