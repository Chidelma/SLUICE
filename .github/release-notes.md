### Install

Sluice is a web server, `sluice-server`, made to run in a container on a home server or in K3s. Build the image with `scripts/docker-build.sh`, then run it as the README's **Running in a container** section says. `deploy/k3s/sluice.yaml` is an example for K3s.

Sluice stores no secret keys. Connected buckets and mirrors use an AWS profile from the server's `~/.aws/credentials` file, the same file the AWS command line and SDKs use.
