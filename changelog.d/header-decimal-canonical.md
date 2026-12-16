kind: fireline-contract: header decimals are canonical (6.11-0001)
---
`parse_document` now declines a `len=<N>` or `contract_version` written with a leading zero (`len=0157`, `04`) as `MalformedHeader`; before, it read them as their value. KISS-CONTRACT-6.11-0001 binds the header's decimals to the canonical form and requires a typed decline for any other spelling. Found by the KISS#409 sweep (phase 0) and confirmed by running the inputs; new test `a_non_canonical_header_decimal_is_declined`.
