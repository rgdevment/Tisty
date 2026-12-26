# Errors and limits

When Tisty refuses a call, the SDK throws a `Refused` error. Its property `why` has one of these values. [Communication with Tisty](communication.md#handle-an-error) explains how to handle them.

## Reasons for a refusal

<!-- reference:errors -->

The table is shown in the web guide. In the repository, the reasons are in [`errors.json`](https://github.com/rgment-dev/Tisty/blob/main/docs/plugins/reference/en/errors.json) and their codes, in [`rules.json`](https://github.com/rgment-dev/Tisty/blob/main/npm/create-plugin/template/sdk/rules.json).

## General limits

These limits apply to the whole plugin. Some calls also have their own, stated in their entry.

| Limit | Value |
| :-- | :-- |
| Size of a message | 1,000,000 characters |
| Calls under way at the same time | 32 |
| Messages per second | 200 |
