# Router

## Crud Router

### Core Property

| Property | Type | Description |
|----------|------|-------------|
| name | String | API name |
| path | String | API endpoint path |
| model | DevupModel | Target Model |
| default_query | Option<String> | default devup query |
| get_default_query | Option<String> | one, list default devup query
| list_default_query | Option<String> | list default devup query
| one_default_query | Option<String> | one default devup query
| create_default_query | Option<String> | create default devup query
| update_default_query | Option<String> | put, patch default devup query
| put | Option<String> | put default devup query
| patch_default_query | Option<String> | patch default devup query
| delete_default_query | Option<String> | delete default devup query
| tags | Option<Vec<String>> | open api tags
| response_scope | Option<String> | list, one, create, put, patch, delete response scope |
| get_response_scope | Option<String> | list, one response scope |
| list_response_scope | Option<String> | list response scope |
| one_response_scope | Option<String> | one response scope |
| create_response_scope | Option<String> | create response scope |
| update_response_scope | Option<String> | put, patch response scope |
| put_response_scope | Option<String> | put response scope |
| patch_response_scope | Option<String> | patch response scope |
| delete_response_scope | Option<String> | delete response scope |
| auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | auth |
| get_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | one, list auth |
| list_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | list auth |
| one_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | one auth |
| create_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | create auth |
| update_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | put, patch auth |
| put_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | put auth |
| patch_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | patch auth |
| delete_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | delete auth |
| get_route | boolean | one, list route |
| list_route | boolean | list route |
| one_route | boolean | one route |
| create_route | boolean | create route |
| update_route | boolean | put, patch route |
| put_route | boolean | put route |
| patch_route | boolean | patch route |
| delete_route | boolean | delete route |
| response_omit | Option<Vec<String>> | list, one, create, put, patch, delete omited field
| get_response_omit | Option<Vec<String>> | one, list omited field |
| list_response_omit | Option<Vec<String>> | list omited field |
| one_response_omit | Option<Vec<String>> | one omited field |
| create_response_omit | Option<Vec<String>> | create omited field |
| update_response_omit | Option<Vec<String>> | put, patch omited field |
| put_response_omit | Option<Vec<String>> | put omited field |
| patch_response_omit | Option<Vec<String>> | patch omited field |
| delete_response_omit | Option<Vec<String>> | delete omited field |
| response_pick | Option<Vec<String>> | list, one, create, put, patch, delete picked field
| get_response_pick | Option<Vec<String>> | one, list picked field |
| list_response_pick | Option<Vec<String>> | list picked field |
| one_response_pick | Option<Vec<String>> | one picked field |
| create_response_pick | Option<Vec<String>> | create picked field |
| update_response_pick | Option<Vec<String>> | put, patch picked field |
| put_response_pick | Option<Vec<String>> | put picked field |
| patch_response_pick | Option<Vec<String>> | patch picked field |
| delete_response_pick | Option<Vec<String>> | delete picked field |
| update_omit | Option<Vec<String>> | omited field when put, patch |
| put_omit | Option<Vec<String>> | omited field when put |
| patch_omit | Option<Vec<String>> | omited field when patch |
| update_pick | Option<Vec<String>> | picked field when put, patch |
| put_pick | Option<Vec<String>> | picked field when put |
| patch_pick | Option<Vec<String>> | picked field when patch |
| size | u32 | pagination size |
| list_comment | Option<String> | list comment |
| one_comment | Option<String> | one comment |
| create_comment | Option<String> | create comment |
| put_comment | Option<String> | put comment |
| patch_comment | Option<String> | patch comment |
| delete_comment | Option<String> | delete comment |
| list_sort | Option<String> | list sort |
| deny_sort_fields | Option<Vec<String>> | deny sort fields |
| deny_query_fields | Option<Vec<String>> | deny query fields |









### Runtime Property

| Property | Type | Target | Description |
|----------|------|--------|-------------|
| name | Option<String> | name | API name |
| prefix | String | path | Add prefix to path |
| model | DevupModel | model | Target Model |
| default_query | Option<String> | default_query | default devup query
| get_default_query | Option<String> | get_default_query | one, list default devup query
| list_default_query | Option<String> | list_default_query | list default devup query
| one_default_query | Option<String> | one_default_query | one default devup query
| create_default_query | Option<String> | create_default_query | create default devup query
| update_default_query | Option<String> | update_default_query | put, patch default devup query
| put_default_query | Option<String> | put_default_query | put default devup query
| patch_default_query | Option<String> | patch_default_query | patch default devup query
| delete_default_query | Option<String> | delete_default_query | delete default devup query
| tags | Option<Vec<String>> | tags | open api tags
| response_scope | Option<String> | response_scope | list, one, create, put, patch, delete response scope |
| get_response_scope | Option<String> | get_response_scope | one, list response scope |
| list_response_scope | Option<String> | list_response_scope | list response scope |
| one_response_scope | Option<String> | one_response_scope | one response scope |
| create_response_scope | Option<String> | create_response_scope | create response scope |
| update_response_scope | Option<String> | update_response_scope | put, patch response scope |
| put_response_scope | Option<String> | put_response_scope | put response scope |
| patch_response_scope | Option<String> | patch_response_scope | patch response scope |
| delete_response_scope | Option<String> | delete_response_scope | delete response scope |
| auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | auth | list, one, create, put, patch, delete auth |
| get_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | get_auth | one, list auth |
| list_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | list_auth | list auth |
| one_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | one_auth | one auth |
| create_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | create_auth | create auth |
| update_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | update_auth | put, patch auth |
| put_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | put_auth | put auth |
| patch_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | patch_auth | patch auth |
| delete_auth | Option<String \| "LoggedIn" \| "LoggedOut" \| "Any"> | delete_auth | delete auth |
| get_route | boolean | get_route | one, list route |
| list_route | boolean | list_route | list route |
| one_route | boolean | one_route | one route |
| create_route | boolean | create_route | create route |
| update_route | boolean | update_route | put, patch route |
| put_route | boolean | put_route | put route |
| patch_route | boolean | patch_route | patch route |
| delete_route | boolean | delete_route | delete route |
| response_omit | Option<Vec<String>> | response_omit | list, one, create, put, patch, delete response omit |
| get_response_omit | Option<Vec<String>> | get_response_omit | one, list response omit |
| list_response_omit | Option<Vec<String>> | list_response_omit | list response omit |
| one_response_omit | Option<Vec<String>> | one_response_omit | one response omit |
| create_response_omit | Option<Vec<String>> | create_response_omit | create response omit |
| update_response_omit | Option<Vec<String>> | update_response_omit | put, patch response omit |
| put_response_omit | Option<Vec<String>> | put_response_omit | put response omit |
| patch_response_omit | Option<Vec<String>> | patch_response_omit | patch response omit |
| delete_response_omit | Option<Vec<String>> | delete_response_omit | delete response omit |
| response_pick | Option<Vec<String>> | response_pick | list, one, create, put, patch, delete picked field
| get_response_pick | Option<Vec<String>> | get_response_pick | one, list picked field |
| list_response_pick | Option<Vec<String>> | list_response_pick | list picked field |
| one_response_pick | Option<Vec<String>> | one_response_pick | one picked field |
| create_response_pick | Option<Vec<String>> | create_response_pick | create picked field |
| update_response_pick | Option<Vec<String>> | update_response_pick | put, patch picked field |
| put_response_pick | Option<Vec<String>> | put_response_pick | put picked field |
| patch_response_pick | Option<Vec<String>> | patch_response_pick | patch picked field |
| delete_response_pick | Option<Vec<String>> | delete_response_pick | delete picked field |
| update_omit | Option<Vec<String>> | update_omit | omited field when put, patch |
| put_omit | Option<Vec<String>> | put_omit | omited field when put |
| patch_omit | Option<Vec<String>> | patch_omit | omited field when patch |
| update_pick | Option<Vec<String>> | update_pick | picked field when put, patch |
| put_pick | Option<Vec<String>> | put_pick | picked field when put |
| patch_pick | Option<Vec<String>> | patch_pick | picked field when patch |
| size | u32 | size | pagination size |
| list_comment | Option<String> | list_comment | list comment |
| one_comment | Option<String> | one_comment | one comment |
| create_comment | Option<String> | create_comment | create comment |
| put_comment | Option<String> | put_comment | put comment |
| patch_comment | Option<String> | patch_comment | patch comment |
| delete_comment | Option<String> | delete_comment | delete comment |
| list_sort | Option<String> | list_sort | list sort |
| deny_sort_fields | Option<Vec<String>> | deny_sort_fields | deny sort fields |
| deny_query_fields | Option<Vec<String>> | deny_query_fields | deny query fields |
| list_before_callback | Option<Func> | - | list_before_callback |
| list_after_callback | Option<Func> | - | list_after_callback |
| one_before_callback | Option<Func> | - | one_before_callback |
| one_after_callback | Option<Func> | - | one_after_callback |
| create_before_callback | Option<Func> | - | create_before_callback |
| create_after_callback | Option<Func> | - | create_after_callback |
| put_before_callback | Option<Func> | - | put_before_callback |
| put_after_callback | Option<Func> | - | put_after_callback |
| patch_before_callback | Option<Func> | - | patch_before_callback |
| patch_after_callback | Option<Func> | - | patch_after_callback |
| delete_before_callback | Option<Func> | - | delete_before_callback |
| delete_after_callback | Option<Func> | - | delete_after_callback |


## Singleton Router

### Core Property

### Runtime Property

## Proxy Router

### Core Property

### Runtime Property

## Auth Router

### Core Property

### Runtime Property

## Custom Router

### Core Property

### Runtime Property

