| timestamp                                                  | accepted by [RFC 3339] | accepted by `rfc3339-jiff` | accepted by [`chrono`] | accepted by [`jiff::Timestamp`]     |
|------------------------------------------------------------|------------------------|--------------------------|------------------------|-------------------------------------|
| `2021-04-01T10:52:37Z`                                     | ✅                     | ✅                       | ✅                     | ✅                                  |
| `2021-04-01T10:52:37.123456789-08:00`                      | ✅                     | ✅                       | ✅                     | ✅                                  |
| `2021-04-01 10:52:37Z`[^space]                             | ✅                     | ✅                       | ✅                     | ✅                                  |
| `2021-04-01t10:52:37z`                                     | ✅                     | ✅                       | ✅                     | ✅                                  |
| `2016-12-31T23:59:60Z`[^leap]                              | ✅                     | ✅                       | ✅                     | ✅                                  |
| `2021-04-01T10:52:37.1234567891Z`                          | ✅                     | ✅                       | ✅                     | ❌                                  |
| `9999-12-31T23:59:59Z`[^max]                               | ✅                     | ❌                       | ✅                     | ❌                                  |
| `2021-04-01T10:52:37−08:00`[^minus]                        | ❌                     | ❌                       | ✅                     | ❌                                  |
| `2021-04-01T10:52:37,123Z`                                 | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37-0800`                                 | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37-08`                                   | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37+05:30:00`                             | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52Z`                                        | ❌                     | ❌                       | ❌                     | ✅                                  |
| `20210401T105237Z`                                         | ❌                     | ❌                       | ❌                     | ✅                                  |
| `+002021-04-01T10:52:37Z`                                  | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37Z[UTC]`[^rfc9557]                      | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37-08:00[America/Los_Angeles]`[^rfc9557] | ❌                     | ❌                       | ❌                     | ✅                                  |
| `2021-04-01T10:52:37`                                      | ❌                     | ❌                       | ❌                     | ❌                                  |
| `2021-04-01`                                               | ❌                     | ❌                       | ❌                     | ❌                                  |

[^space]: [RFC 3339] requires `T`, but a note in section 5.6 lets applications
    use a space instead for readability.

[^leap]: `rfc3339-jiff` and [`jiff`] read a leap second as `:59`, keeping any
    fraction, since jiff can't represent leap seconds. As a result,
    `2016-12-31T23:59:60.2Z` sorts before `2016-12-31T23:59:59.7Z`, even though it
    happened later.

[^max]: This instant is past the largest one jiff can represent.

[^minus]: The offset starts with U+2212 MINUS SIGN rather than an ASCII
    hyphen.

[^rfc9557]: The bracketed suffix comes from [RFC 9557], which extends
    [RFC 3339] with annotations such as a time zone name. [RFC 3339] itself
    doesn't allow it.

[`chrono`]: https://docs.rs/chrono/latest/chrono/struct.DateTime.html#method.parse_from_rfc3339
[RFC 9557]: https://www.rfc-editor.org/info/rfc9557/
