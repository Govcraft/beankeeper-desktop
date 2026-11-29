# Beankeeper plugins for Claude

This is the Claude plugin marketplace for [Beankeeper](https://beankeeper.app/),
bookkeeping you do by asking. It offers one plugin, `beankeeper`: the guide
that teaches Claude how to keep your books in Beankeeper, a program on your
computer. Your books stay on that computer.

## Install the plugin

In the Claude app, open Customize > Plugins > Add > Add marketplace and enter
this repository's URL. In Claude Code:

```
/plugin install beankeeper --marketplace Govcraft/beankeeper-claude-plugins
```

Then say "Set up my books." If Beankeeper isn't on your computer yet, Claude
gives you the one download for the Claude app, or installs it for you in
Claude Code. It is free to try for 30 days.

See [the plugin's README](plugins/beankeeper/README.md) for what it does and
what to ask.

## Where this comes from

This repository is generated from
[Govcraft/beankeeper-desktop](https://github.com/Govcraft/beankeeper-desktop)
by `python scripts/release.py claude-plugin`, which writes this README, the
catalog and `plugins/beankeeper/` from the same files as the signed
`claude-plugin.zip`. Make changes there, not here. For help, write to
support@beankeeper.app.
