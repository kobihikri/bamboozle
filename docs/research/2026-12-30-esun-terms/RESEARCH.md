```json
{
  "question": "What do eSUN's terms of service allow a tool to do with the Bambu Studio filament files eSUN publishes?",
  "date": "2026-12-30",
  "slug": "esun-terms",
  "sources": [
    {"url": "https://www.esun3d.com/wiki/terms-conditions", "fetched": "2026-12-30", "standing": "primary: the vendor's own terms, the whole page copied as text (21,595 bytes) from Firefox on the recorder virtual machine with the owner's approval; the page answers a script with 403"},
    {"url": "https://www.esun3d.com/parameters-download", "fetched": "2026-12-30", "standing": "primary: the vendor's download page, as recorded in docs/design/research.md from the same browser"}
  ],
  "verdict": "answered",
  "tags": ["esun", "terms", "licence", "acquisition", "bring", "fetch", "bambu-studio"],
  "staleness": {"class": "volatile", "review_by": "2027-03-30"}
}
```

# What eSUN's terms allow a tool to do with eSUN's filament files

## Question

bamboozle is to import eSUN's Bambu Studio filament presets. eSUN publishes
them as `Bambu_Lab.zip` on its download page, "free, no account needed".
Before any eSUN code is written: what may the tool do with those files?

## How it was read

The terms page was opened in Firefox on the recorder virtual machine and
its whole text copied. It is a shop's general terms: an overview and
nineteen numbered sections. The terms are quoted here only in the short
passages the conclusion rests on; the text itself is not kept in this
repository, because section 2 forbids reproducing the service.

Sections in the source: 19

## Section by section

### Overview

The site is operated by eSUN. Visiting it is agreeing: "By accessing or
using any part of the site, you agree to be bound by these Terms of
Service." The terms cover "all users of the site, including without
limitation users who are browsers". The store is hosted by Ueeshop.

### 1. Online Store Terms

Age of majority; no illegal or unauthorised use, "including but not
limited to copyright laws"; no worms, viruses or destructive code. A
breach ends the service at once. Nothing about the downloads.

### 2. General Conditions

eSUN may refuse service to anyone. The clause the design rests on: "You
agree not to reproduce, duplicate, copy, sell, resell or exploit any
portion of the Service, use of the Service, or access to the Service or
any contact on the website through which the service is provided, without
express written permission by us."

### 3. Accuracy, Completeness and Timeliness of Information

The site's material is "for general information only"; eSUN may change it
at any time and owes no update. So a published preset may change or go
without notice.

### 4. Modifications to the Service and Prices

eSUN may "modify or discontinue the Service (or any part or content
thereof) without notice". The download page and its address carry no
promise of staying.

### 5. Products or Services

Sales terms: limited quantities, colours on a monitor, the right to limit
sales by person or region. No warranty that "information, or other
material purchased or obtained by you will meet your expectations".

### 6. Accuracy of Billing and Account Information

Orders, accounts and billing details. Nothing that bears on the files.

### 7. Optional Tools

About third-party tools eSUN may give access to, "as is" and at the
user's own risk. It speaks of tools eSUN offers, not of tools that visit
eSUN; it grants nothing to bamboozle and forbids nothing.

### 8. Third-Party Links

eSUN answers for no third-party site or material. Nothing that bears on
the files.

### 9. User Comments, Feedback and Other Submissions

What a user sends to eSUN may be used by eSUN freely. bamboozle sends
nothing.

### 10. Personal Information

Points at the privacy policy. bamboozle sends no personal information.

### 11. Errors, Inaccuracies and Omissions

The site may hold errors and eSUN may correct them without notice. As
section 3: a preset is taken as published, with no promise behind it.

### 12. Prohibited Uses

A list of what the site and its content may not be used for. Three items
bear on the tool: "(d) to infringe upon or violate our intellectual
property rights", "(i) to spam, phish, pharm, pretext, spider, crawl, or
scrape", and "(k) to interfere with or circumvent the security features
of the Service". eSUN may end a user's access for any of them.

### 13. Disclaimer of Warranties; Limitation of Liability

Everything is provided "'as is' and 'as available'", with no warranty of
accuracy or fitness, and eSUN is liable for no damage from "any content
(or product) posted, transmitted, or otherwise made available via the
service". The presets carry no warranty.

### 14. Indemnification

The user holds eSUN harmless from claims that follow from the user's own
breach of the terms or of a third party's rights.

### 15. Severability

A clause found unenforceable is cut out; the others stand.

### 16. Termination

The terms last until either side ends them; eSUN may end them, and deny
access, on a suspected breach.

### 17. Entire Agreement

These terms and the policies posted on the site are the whole agreement.
So nothing outside them, the download page's "free, no account needed"
included, is stated to widen what section 2 allows.

### 18. Changes to Terms of Service

eSUN may change the terms by posting; continued use accepts the change.
This record is of the text as it stood on 2026-12-30.

### 19. Contact Information

Questions go to the address the page gives for its store. That is where
written permission under section 2 would be asked for.

## Evidence and interpretation

Evidence: the terms name no licence for the downloadable presets and no
section mentions them. Section 2 forbids reproducing or copying "any
portion of the Service" without written permission. Section 12 (i)
forbids using the site to "spider, crawl, or scrape", and (k) forbids
getting round its security features. The site answers a scripted request
for its pages with 403. The download page offers the packages free, with
no account, and tells the visitor to import them into the slicer.

Interpretation, not finding: a person downloading the package in their
browser and importing it into their own Bambu Studio is the use the
download page itself describes. A tool that fetches the package with its
own request is an automated visit; whether one request for one published
file is "scraping" is arguable, and the site's own refusal of scripts
settles it in practice. The owner's reading, given on 2026-12-30, is that
the presets are published openly with their parameters and using them is
no issue; that reading fits a person's own import and does not reach
redistribution.

## Conclusion

1. bamboozle never carries, bundles, mirrors or republishes eSUN's files,
   in the program, the repository, a release or a test. Fixtures are
   written here, shaped like eSUN's, never copied.
2. eSUN's package arrives by the bring strategy: the person downloads
   `Bambu_Lab.zip` from eSUN's own page and the tool finds it. The tool
   names the page and says, in the shared sentence, that the files come
   from the manufacturer's site and belong to the manufacturer.
3. The fetch strategy is not composed for eSUN. The site refuses a
   script, section 12 (i) names crawling and scraping, and the tool does
   not disguise itself as a browser to get past either (section 12 (k)).
4. On the person's machine the tool reads the package, writes the chosen
   filament presets into their Studio folder under a name of its own
   form, and passes the process files over. Nothing leaves the machine.
5. eSUN may change or remove the package and its terms without notice
   (sections 3, 4, 18); a package of another shape is refused with a
   reason, and this record is reviewed by the date above.

## Gaps

- The "Intellectual Property Rights" page of the site was found empty
  when the download page was first looked at; it was not opened again.
- No written permission was asked of eSUN. Asking would be the way to
  compose the fetch strategy for eSUN, or to ship anything of theirs.
- This is a reading of the text, not legal advice.
