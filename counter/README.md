# Counter

A small Cloudflare Worker that counts how many people use Strevo, and only those who said yes. It fits in the free plan.

It adds each message to weekly totals and forgets it. It keeps no message, no IP address and no log. Cloudflare sees the address of a request while handling it, and the rate limit uses it for one minute.

## Put it online
You need a free Cloudflare account. Run these in this folder.

1. `npx wrangler@4 login`
2. `npx wrangler@4 d1 create strevo-counter`, then paste the `database_id` it prints into `wrangler.jsonc`.
3. `npx wrangler@4 d1 execute strevo-counter --remote --file schema.sql`
4. `npx wrangler@4 deploy`, which prints the address, like `https://strevo-counter.<name>.workers.dev`.
5. Make a token with `node -e "console.log(crypto.randomBytes(32).toString('base64url'))"`, keep it in your password manager, and give it to `npx wrangler@4 secret put STATS_TOKEN`.

## Switch it on in the app
In the GitHub repository open Settings, Secrets and variables, Actions, Variables. Add `STREVO_COUNTER` with the address from step 4 and `/count` at the end. The next release has the question and the switch. Without the variable the app has neither.

## Read the numbers
Open `/stats` on the same address. The browser asks for a name and a password. The name can be anything, the password is the token. Groups under 5 people are not shown.

## Try it on this computer
1. `npx wrangler@4 d1 execute strevo-counter --local --file schema.sql`
2. Put `STATS_TOKEN=` and 32 or more characters in a file named `.dev.vars`. Git ignores it.
3. `npx wrangler@4 dev`

A debug build of the app reads the address from the environment: `STREVO_COUNTER=http://127.0.0.1:8787/count`.

## Take it down
`npx wrangler@4 delete`, then `npx wrangler@4 d1 delete strevo-counter`. The app tries once a week, gets no answer and stays silent.
