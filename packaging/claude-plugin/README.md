# Beankeeper

Bookkeeping you do by asking. Share your bank statements and Claude catches up
your books, then tells you how the month went and who owes you. Beankeeper
keeps double-entry books for every company you own on your own computer,
checks that every entry adds up, and gives you a receipt for every change, so
any change can be undone.

## Get started

This plugin is the guide that teaches Claude how to keep your books. The books
themselves live in Beankeeper, a program on your computer, for Mac, Windows
and Linux.

1. Add this plugin.
2. Say "Set up my books."
3. If Beankeeper isn't on your computer yet, Claude gives you one download for
   the Claude app. Open it with Claude and choose Install, then quit and
   reopen Claude.

After that, Beankeeper works in chat and in Cowork tasks on your computer. In
Claude Code, Claude installs and connects Beankeeper for you when you ask.

You can try Beankeeper free for 30 days with no email and no credit card.
After the trial, recording in your books needs a one-time license. Your books
stay readable, exportable and backed up without one. See
[pricing](https://beankeeper.app/#pricing).

## Things to ask

- "Create demo books." The demo uses made-up figures and stays separate from
  your real books.
- "Here's my November statement. Record what's new."
- "How did last month go, and who owes me?"
- "Undo that last change."

## What this plugin contains

One file of instructions, `skills/beankeeper/SKILL.md`, and nothing else that
runs. The plugin has no program, no connection of its own and no cloud
connector.

The guide tells Claude how to get Beankeeper onto your computer. In the Claude
app, it sends you to [beankeeper.app](https://beankeeper.app/download/) for the
signed Beankeeper extension, which you install yourself. In Claude Code, it
has Claude download the installer from beankeeper.app and run it. That
installer checks the release's SHA-256 checksums and Sigstore signatures
before it runs the downloaded program, and stops if a check fails.

## Your books stay on your computer

There is no Beankeeper account and no Beankeeper cloud. Your books are an
encrypted file on your computer. Beankeeper never receives them.

Beankeeper goes online for two things. It contacts the Beankeeper license
service when you start a trial, activate a license or return one, and that
request never carries your books. Once a day it checks GitHub for a newer
signed release, which you can turn off. Bank feeds and payment connections
are off unless you turn them on.

Claude sees what it reads from your books to answer you, under the terms of
your Claude plan. See the [privacy policy](https://beankeeper.app/privacy/).

## Install from Claude Code

```
/plugin install beankeeper --marketplace Govcraft/beankeeper-claude-plugins
```

## License and support

Beankeeper and this plugin are source-available under the terms in
[LICENSE.md](LICENSE.md). The ledger underneath is open source at
[Govcraft/beankeeper](https://github.com/Govcraft/beankeeper). For help, write
to support@beankeeper.app.
