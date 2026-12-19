### Install

Sluice is a web server, `sluice-server`, made to run in a container on a home server or in K3s. The image for x86-64 and arm64 servers is `ghcr.io/chidelma/sluice` with this release's version as its tag (the version without the `v`), and `latest`. Run it as the README's **Running in a container** section says, or build it yourself with `scripts/docker-build.sh`. `deploy/k3s/sluice.yaml` is an example for K3s.

Sluice stores no secret keys. Connected buckets and mirrors use an AWS profile from the server's `~/.aws/credentials` file, the same file the AWS command line and SDKs use.
