# Contract: a vendor's catalogue

**Facade.** The port `bamboozle_run::Catalogue`. One strategy per vendor:
Polymaker, eSUN. The same suite runs against every vendor, each given a
package shaped like that vendor's own; adding a vendor adds a row, not a test.

- **CAT-1** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) `vendor` answers the vendor's name as the user reads it.
- **CAT-2** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) `hosts` answers every host the vendor's files come from, and `licence` its name and where it is stated.
- **CAT-3** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) `offers(package, printers)` answers one offer per filament the vendor publishes for those printers, with its material family and the nozzle sizes published, and none for a printer the vendor does not serve.
- **CAT-4** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) `preset(package, offer, nozzle)` answers a preset named `<vendor> <material> @<printer> <nozzle> nozzle` that inherits what the vendor's file inherits.
- **CAT-5** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) A package that is not the vendor's shape is refused with a reason, never read as empty.
- **CAT-6** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) Files of another kind in the package, such as process settings, are left alone and never offered.
- **CAT-7** (catalogue-polymaker-holds-the-contract, catalogue-esun-holds-the-contract) Each call reports the bytes it read.
- **CAT-9** (every-line-is-run-by-a-contract-test) `preset` for a filament the package does not hold for that printer is refused, naming the filament.
- **CAT-10** (every-line-is-run-by-a-contract-test) `preset` whose stored file cannot be had, or reads as no preset, is refused with the reason.
- **CAT-11** (unnamed-family-is-other) A filament whose name carries none of the known material families is offered under the family "Other", never under an empty one.
- **CAT-8** (presets-are-made-for-the-printer-asked) The preset's file lists the printer asked, at the nozzle size asked, among the printers it is for, whatever the vendor's stored file lists.
- **CAT-12** (catalogue-names-a-preset-unfetched) `named(offer, nozzle)` answers the name the preset of that offer will carry, without asking anything of the package; the preset, once had, carries that very name.
- **CAT-13** (a-vendor-says-who-published) `publisher` answers who published the vendor's files: the vendor itself, unless somebody else gathered them.
