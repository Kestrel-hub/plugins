# Spam Guard
Spot giveaway scams, private contact requests and credential bait. This review policy has no command.

## Setup
Install this build, then choose it in Moderation under Spam Guard. Enable Moderation and save. Review the Spam queue before adjusting the threshold. The guest only returns a classification. Kestrel can separately remove posts when an administrator configures a deletion threshold, exempt staff and a log channel. Leave the deletion threshold blank for review only.

## How it works
The host sends normalized text to a local WebAssembly rule set. Compound giveaway patterns outweigh a low model score. The host can raise the score for custom phrases, repeated posts and recent joins.

## Privacy
The guest has no network access. Optional model review sends current message text and context counts to the operator's configured service. Only enable this with permission. The dashboard stores scores, reason labels and Discord references, not message bodies.
