import hashlib
import json
import sys


class SourcePins:
    SCRIPT = "/shared/vendor/duvay/duvay.min.js"
    STYLE = "/shared/vendor/duvay/duvay.min.css"

    def __init__(self, manifest_path, pin_path):
        self.manifest_path = manifest_path
        self.pin = json.load(open(pin_path))

    def write(self):
        manifest = json.load(open(self.manifest_path))
        tac = manifest["tac"]
        tac["scriptSources"][self.SCRIPT] = self.source(self.SCRIPT)
        tac["styleSources"][self.STYLE] = dict(kind="vendor", **self.source(self.STYLE))
        with open(self.manifest_path, "w") as file:
            json.dump(manifest, file, indent=2)
            file.write("\n")

    def source(self, path):
        return {
            "package": self.pin["package"],
            "version": self.pin["version"],
            "license": self.pin["license"],
            "sha256": self.digest(path),
        }

    def digest(self, path):
        with open("web/client" + path, "rb") as file:
            return hashlib.sha256(file.read()).hexdigest()


SourcePins(sys.argv[1], sys.argv[2]).write()
