# Refresh an authorized bank feed

Beankeeper Desktop stores Plaid credentials in the computer’s native
credential store. The agent uses the approved feed to stage new
transactions. It can review the staged items and post or propose them
under your chosen access mode.

## Authorize Plaid locally

Use your Plaid Link host to authorize a bank or test account and get its
account ID and Item access token. Have the account’s Plaid client ID and
secret available. For a trial of the workflow, choose the Plaid Sandbox.

Save a private JSON file with the keys `client_id`, `secret`, and
`access_token`. Restrict it to your OS account and keep it out of chat,
shared folders, and shell history. On macOS or Linux, the file should have
mode 0600. On Windows, use a protected access list granting access to your
account and Local System.

In your local terminal, run the following with the company and bank account
code for your books.

```sh
bk --company acme bank-feed authorize \
  --account 1000 --provider-account ACCOUNT_ID --currency USD \
  --environment sandbox --credentials-file PRIVATE_FILE
```

This local command checks your existing Desktop owner credential. Once it
succeeds, remove the temporary input file. To renew access after Plaid
requests a login, use your Plaid Link host’s update mode. If your host
replaces the credentials, repeat the command with the same mapping and the
renewed credentials. The running service uses
the new credentials on its next refresh.

## Ask the agent to refresh

Ask the agent to refresh the feed and show any staged transactions that need
review. It will list the configured feeds, sync the selected feed, and review
the new revisions before linking or posting. If you require approval, the
agent submits the proposed posting for your decision.

`bank_feed_connections`, `bank_feed_sync`, `bank_feed_list` and
`bank_feed_review` are available over MCP to the usual agent connection.
A read-only agent can inspect staged items. A refresh with missing or rejected
authorization leaves the saved cursor unchanged.

For an equivalent local refresh, run
`bk --db BOOKS --company acme bank-feed sync FEED_ID`.

[Core bank feed reference](https://github.com/Govcraft/beankeeper/blob/main/docs/bank-feeds.md)
