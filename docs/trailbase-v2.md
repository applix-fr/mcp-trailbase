# Overview | TrailBase

## TrailBase 0.2.0

[Section titled “TrailBase 0.2.0”](https://trailbase.io/api/#overview)

---
Source: [Overview](https://trailbase.io/api/)

# Exchange authorization code for auth tokens. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/token \  --header 'Content-Type: application/json' \  --data '{ "authorization_code": "example", "pkce_code_verifier": "example" }'
```

This API endpoint is meant for client-side applications (SPA, mobile, desktop, …) using the web-auth flow.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/auth_code_to_token_handler/#request-body)

Media type application/json

object

**authorization\_code**

string | null

**pkce\_code\_verifier**

string | null

##### Example generated

```
{  "authorization_code": "example",  "pkce_code_verifier": "example"}
```

Converts auth & pkce codes to tokens.

Media type application/json

object

**auth\_token**

required

string

**csrf\_token**

required

string

**refresh\_token**

required

string

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example",  "refresh_token": "example"}
```

---
Source: [Exchange authorization code for auth tokens.](https://trailbase.io/api/operations/auth_code_to_token_handler/)

# Confirm a change of email address. | TrailBase

GET

/api/auth/v1/change\_email/confirm/:email\_verification\_code

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/change_email/confirm/:email_verification_code
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/change_email_confirm_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/change_email_confirm_handler/#200)

Success, when redirect\_uri is not present.

### 303

[Section titled “303 ”](https://trailbase.io/api/operations/change_email_confirm_handler/#303)

Success, when redirect\_uri is present.

---
Source: [Confirm a change of email address.](https://trailbase.io/api/operations/change_email_confirm_handler/)

# Request an email change. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/change_email/request \  --header 'Content-Type: application/json' \  --data '{ "csrf_token": "example", "err_redirect_uri": "example", "new_email": "example", "old_email": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/change_email_request_handler/#query-parameters)

**redirect\_uri**

string | null

Success (and error if err\_redirect\_uri not present) redirect target for non-JSON requests.

**err\_redirect\_uri**

string | null

Error redirect target for non-JSON requests.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/change_email_request_handler/#request-body)

Media type application/json

object

**csrf\_token**

required

string

**err\_redirect\_uri**

Error redirect target for non-JSON requests.

string | null

**new\_email**

required

string

**old\_email**

Old email address. Only required in form mode.

string | null

**redirect\_uri**

Success (and error if err\_redirect\_uri not present) redirect target for non-JSON requests.

string | null

##### Example generated

```
{  "csrf_token": "example",  "err_redirect_uri": "example",  "new_email": "example",  "old_email": "example",  "redirect_uri": "example"}
```

Success, when redirect\_uri is not present and JSON input

Success, when redirect\_uri is present or HTML form input

Bad request.

User conflict.

Too many attempts.

---
Source: [Request an email change.](https://trailbase.io/api/operations/change_email_request_handler/)

# Request a change of password. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/change_password \  --header 'Content-Type: application/json' \  --data '{ "err_redirect_uri": "example", "new_password": "example", "new_password_repeat": "example", "old_password": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/change_password_handler/#query-parameters)

**redirect\_uri**

string | null

Success (and error if err\_redirect\_uri not present) redirect target for non-JSON requests.

**err\_redirect\_uri**

string | null

Error redirect target for non-JSON requests.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/change_password_handler/#request-body)

Media type application/json

object

**err\_redirect\_uri**

Error redirect target for non-JSON requests.

string | null

**new\_password**

required

string

**new\_password\_repeat**

required

string

**old\_password**

required

string

**redirect\_uri**

Success (and error if err\_redirect\_uri not present) redirect target for non-JSON requests.

string | null

##### Example generated

```
{  "err_redirect_uri": "example",  "new_password": "example",  "new_password_repeat": "example",  "old_password": "example",  "redirect_uri": "example"}
```

Success, when redirect\_uri not present.

Success, when redirect\_uri present.

---
Source: [Request a change of password.](https://trailbase.io/api/operations/change_password_handler/)

# create_avatar_handler | TrailBase

POST

/api/auth/v1/avatar/

Select code sample

```
curl --request POST \  --url https://example.com/api/auth/v1/avatar/
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/create_avatar_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/create_avatar_handler/#200)

Deletion success

---
Source: [create_avatar_handler](https://trailbase.io/api/operations/create_avatar_handler/)

# delete_avatar_handler | TrailBase

DELETE

/api/auth/v1/avatar/

Select code sample

```
curl --request DELETE \  --url https://example.com/api/auth/v1/avatar/
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/delete_avatar_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/delete_avatar_handler/#200)

Deletion success

---
Source: [delete_avatar_handler](https://trailbase.io/api/operations/delete_avatar_handler/)

# get_avatar_handler | TrailBase

GET

/api/auth/v1/avatar/:b64\_user\_id

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/avatar/:b64_user_id
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/get_avatar_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/get_avatar_handler/#200)

Optional Avatar file

---
Source: [get_avatar_handler](https://trailbase.io/api/operations/get_avatar_handler/)

# Log in users by email and password. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/login \  --header 'Content-Type: application/json' \  --data '{ "email": "example", "mfa_redirect_uri": "example", "password": "example", "pkce_code_challenge": "example", "redirect_uri": "example", "response_type": "token" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/login_handler/#query-parameters)

**redirect\_uri**

string | null

**mfa\_redirect\_uri**

string | null

**response\_type**

**pkce\_code\_challenge**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/login_handler/#request-body)

Media type application/json

object

**email**

required

string

**mfa\_redirect\_uri**

string | null

**password**

required

string

**pkce\_code\_challenge**

string | null

**redirect\_uri**

string | null

**response\_type**

Auth, refresh & CSRF tokens.

Media type application/json

object

**auth\_token**

required

string

**csrf\_token**

required

string

**refresh\_token**

required

string

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example",  "refresh_token": "example"}
```

Form Fail OR Auth, refresh & CSRF tokens via cookies.

Unauthorized

Forbidden, when login succeeded but MFA is needed.

Media type application/json

object

**mfa\_token**

required

string

##### Example generated

```
{  "mfa_token": "example"}
```

---
Source: [Log in users by email and password.](https://trailbase.io/api/operations/login_handler/)

# Log in users by email and password. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/login_mfa \  --header 'Content-Type: application/json' \  --data '{ "mfa_redirect_uri": "example", "mfa_token": "example", "pkce_code_challenge": "example", "redirect_uri": "example", "response_type": "token", "totp": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/login_mfa_handler/#query-parameters)

**redirect\_uri**

string | null

**mfa\_redirect\_uri**

string | null

**response\_type**

**pkce\_code\_challenge**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/login_mfa_handler/#request-body)

Media type application/json

object

**mfa\_redirect\_uri**

string | null

**mfa\_token**

required

string

**pkce\_code\_challenge**

string | null

**redirect\_uri**

string | null

**response\_type**

**totp**

string | null

Auth & refresh tokens.

Media type application/json

object

**auth\_token**

required

string

**csrf\_token**

required

string

**refresh\_token**

required

string

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example",  "refresh_token": "example"}
```

---
Source: [Log in users by email and password.](https://trailbase.io/api/operations/login_mfa_handler/)

# login_otp_handler | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/otp/login \  --header 'Content-Type: application/json' \  --data '{ "code": "example", "email": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/login_otp_handler/#query-parameters)

**email**

string | null

**code**

string | null

**redirect\_uri**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/login_otp_handler/#request-body)

Media type application/json

object

**code**

string | null

**email**

string | null

**redirect\_uri**

string | null

##### Example generated

```
{  "code": "example",  "email": "example",  "redirect_uri": "example"}
```

Auth tokens for JSONl logins.

Media type application/json

object

**auth\_token**

required

string

**csrf\_token**

required

string

**refresh\_token**

required

string

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example",  "refresh_token": "example"}
```

For form logins.

Bad request

---
Source: [login_otp_handler](https://trailbase.io/api/operations/login_otp_handler/)

# Check login status. | TrailBase

GET

/api/auth/v1/status

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/status
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/login_status_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/login_status_handler/#200)

Auth & refresh tokens.

Media type application/json

object

**auth\_token**

string | null

**csrf\_token**

string | null

**refresh\_token**

string | null

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example",  "refresh_token": "example"}
```

---
Source: [Check login status.](https://trailbase.io/api/operations/login_status_handler/)

# Logs out the current user and delete **all** pending sessions for that user. | TrailBase

GET

/api/auth/v1/logout

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/logout
```

Relies on the client to drop any auth tokens. We delete the session to avoid refresh tokens bringing a logged out session back to live.

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/logout_handler/#parameters)

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/logout_handler/#query-parameters)

**redirect\_uri**

string | null

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/logout_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/logout_handler/#200)

Auth & refresh tokens.

---
Source: [Logs out the current user and delete **all** pending sessions for that user.](https://trailbase.io/api/operations/logout_handler/)

# Logs out the current user and deletes the specific session for the given refresh token. | TrailBase

POST

/api/auth/v1/logout

Select code sample

```
curl --request POST \  --url https://example.com/api/auth/v1/logout \  --header 'Content-Type: application/json' \  --data '{ "refresh_token": "example" }'
```

Relies on the client to drop any auth tokens.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/post_logout_handler/#request-body)

Media type application/json

object

**refresh\_token**

required

string

##### Example generated

```
{  "refresh_token": "example"}
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/post_logout_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/post_logout_handler/#200)

Auth & refresh tokens.

---
Source: [Logs out the current user and deletes the specific session for the given refresh token.](https://trailbase.io/api/operations/post_logout_handler/)

# Refreshes auth tokens given a refresh token. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/refresh \  --header 'Content-Type: application/json' \  --data '{ "refresh_token": "example" }'
```

NOTE: This is a json-only API, since cookies will be auto-refreshed.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/refresh_handler/#request-body)

Media type application/json

object

**refresh\_token**

required

string

##### Example generated

```
{  "refresh_token": "example"}
```

Refreshed auth tokens.

Media type application/json

object

**auth\_token**

required

string

**csrf\_token**

required

string

##### Example generated

```
{  "auth_token": "example",  "csrf_token": "example"}
```

---
Source: [Refreshes auth tokens given a refresh token.](https://trailbase.io/api/operations/refresh_handler/)

# Verify the current user's TOTP | TrailBase

POST

/api/auth/v1/totp/confirm

Select code sample

```
curl --request POST \  --url https://example.com/api/auth/v1/totp/confirm \  --header 'Content-Type: application/json' \  --data '{ "totp": "example", "totp_url": "example" }'
```

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/register_totp_confirm_handler/#request-body)

Media type application/json

object

**totp**

required

string

**totp\_url**

required

string

##### Example generated

```
{  "totp": "example",  "totp_url": "example"}
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/register_totp_confirm_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/register_totp_confirm_handler/#200)

TOTP verified

---
Source: [Verify the current user's TOTP](https://trailbase.io/api/operations/register_totp_confirm_handler/)

# Sign-up user for TOTP second factor. | TrailBase

GET

/api/auth/v1/totp/register

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/totp/register
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/register_totp_request_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/register_totp_request_handler/#200)

TOTP secret and QR code URI.

Media type application/json

object

**png**

string | null

**totp\_url**

required

string

##### Example generated

```
{  "png": "example",  "totp_url": "example"}
```

---
Source: [Sign-up user for TOTP second factor.](https://trailbase.io/api/operations/register_totp_request_handler/)

# Registers a new user with email and password. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/register \  --header 'Content-Type: application/json' \  --data '{ "email": "example", "password": "example", "password_repeat": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/register_user_handler/#query-parameters)

**redirect\_uri**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/register_user_handler/#request-body)

Media type application/json

object

**email**

required

string

**password**

required

string

**password\_repeat**

required

string

**redirect\_uri**

string | null

##### Example generated

```
{  "email": "example",  "password": "example",  "password_repeat": "example",  "redirect_uri": "example"}
```

Form fail OR success, new user registered, or user already exists.

Failed to send verification Email.

---
Source: [Registers a new user with email and password.](https://trailbase.io/api/operations/register_user_handler/)

# Request a new email to verify email address. | TrailBase

GET

/api/auth/v1/verify\_email/trigger

Select code sample

```
curl --request GET \  --url 'https://example.com/api/auth/v1/verify_email/trigger?email=example'
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/request_email_verification_handler/#parameters)

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/request_email_verification_handler/#query-parameters)

**email**

required

string

**redirect\_uri**

string | null

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/request_email_verification_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/request_email_verification_handler/#200)

Email verification sent or user not found, when redirect\_uri not present.

### 303

[Section titled “303 ”](https://trailbase.io/api/operations/request_email_verification_handler/#303)

Email verification sent or user not found, when redirect\_uri present.

### 400

[Section titled “400 ”](https://trailbase.io/api/operations/request_email_verification_handler/#400)

Malformed email address.

---
Source: [Request a new email to verify email address.](https://trailbase.io/api/operations/request_email_verification_handler/)

# request_otp_handler | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/otp/request \  --header 'Content-Type: application/json' \  --data '{ "email": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/request_otp_handler/#query-parameters)

**redirect\_uri**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/request_otp_handler/#request-body)

Media type application/json

object

**email**

required

string

**redirect\_uri**

string | null

##### Example generated

```
{  "email": "example",  "redirect_uri": "example"}
```

OTP sent or user not found, when redirect\_uri not present.

OTP sent or user not found, when redirect\_uri present.

Bad request

Too many attempts

---
Source: [request_otp_handler](https://trailbase.io/api/operations/request_otp_handler/)

# Request a password reset. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/reset_password/request \  --header 'Content-Type: application/json' \  --data '{ "email": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/reset_password_request_handler/#query-parameters)

**redirect\_uri**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/reset_password_request_handler/#request-body)

Media type application/json

object

**email**

required

string

**redirect\_uri**

string | null

##### Example generated

```
{  "email": "example",  "redirect_uri": "example"}
```

Success or user not found, when redirect\_uri not present.

Success or user not found, when redirect\_uri present

Malformed email address.

---
Source: [Request a password reset.](https://trailbase.io/api/operations/reset_password_request_handler/)

# Endpoint for setting a new password after the user has requested a reset and provided a replacement password. | TrailBase

```
curl --request POST \  --url https://example.com/api/auth/v1/reset_password/update \  --header 'Content-Type: application/json' \  --data '{ "password": "example", "password_repeat": "example", "password_reset_token": "example", "redirect_uri": "example" }'
```

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/reset_password_update_handler/#query-parameters)

**redirect\_uri**

string | null

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/reset_password_update_handler/#request-body)

Media type application/json

object

**password**

required

string

**password\_repeat**

required

string

**password\_reset\_token**

required

string

**redirect\_uri**

string | null

##### Example generated

```
{  "password": "example",  "password_repeat": "example",  "password_reset_token": "example",  "redirect_uri": "example"}
```

Success. Redirect to provided `redirect_uri` or login page.

Bad request: invalid redirect\_uri.

Unauthorized: invalid reset code.

---
Source: [Endpoint for setting a new password after the user has requested a reset and provided a
replacement password.](https://trailbase.io/api/operations/reset_password_update_handler/)

# unregister_totp_handler | TrailBase

POST

/api/auth/v1/totp/unregister

Select code sample

```
curl --request POST \  --url https://example.com/api/auth/v1/totp/unregister \  --header 'Content-Type: application/json' \  --data '{ "totp": "example" }'
```

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/unregister_totp_handler/#request-body)

Media type application/json

object

**totp**

required

string

##### Example generated

```
{  "totp": "example"}
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/unregister_totp_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/unregister_totp_handler/#200)

TOTP disabled successfully.

---
Source: [unregister_totp_handler](https://trailbase.io/api/operations/unregister_totp_handler/)

# Request a new email to verify email address. | TrailBase

GET

/api/auth/v1/verify\_email/confirm/:email\_verification\_code

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/verify_email/confirm/:email_verification_code
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/verify_email_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/verify_email_handler/#200)

Email verified, when redirect\_uri not present

### 303

[Section titled “303 ”](https://trailbase.io/api/operations/verify_email_handler/#303)

Email verified, when redirect\_uri present

### 400

[Section titled “400 ”](https://trailbase.io/api/operations/verify_email_handler/#400)

Bad request: invalid redirect\_uri.

### 401

[Section titled “401 ”](https://trailbase.io/api/operations/verify_email_handler/#401)

Unauthorized: invalid reset code.

---
Source: [Request a new email to verify email address.](https://trailbase.io/api/operations/verify_email_handler/)

# This handler receives the ?code=<>&state=<>, uses it to get an external oauth token, gets the user's information, creates a new local user if needed, and finally mints our own tokens. | TrailBase

GET

/api/auth/v1/oauth/{provider}/callback

Select code sample

```
curl --request GET \  --url 'https://example.com/api/auth/v1/oauth/example/callback?code=example&state=example'
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/callback_from_external_auth_provider/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/callback_from_external_auth_provider/#path-parameters)

**provider**

required

string

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/callback_from_external_auth_provider/#query-parameters)

**code**

required

string

**state**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/callback_from_external_auth_provider/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/callback_from_external_auth_provider/#200)

Redirect.

---
Source: [This handler receives the ?code=<>&state=<>, uses it to get an external oauth token, gets the
user's information, creates a new local user if needed, and finally mints our own tokens.](https://trailbase.io/api/operations/callback_from_external_auth_provider/)

# List configured OAuth providers. | TrailBase

GET

/api/auth/v1/oauth/providers

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/oauth/providers
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/list_configured_providers_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/list_configured_providers_handler/#200)

List of OAuth providers.

Media type application/json

object

**providers**

required

List of tuples (, <display\_name>).

Array<array>

##### Example generated

```
{  "providers": [    [      "example"    ]  ]}
```

---
Source: [List configured OAuth providers.](https://trailbase.io/api/operations/list_configured_providers_handler/)

# Log in via external OAuth provider. | TrailBase

GET

/api/auth/v1/oauth/{provider}/login

Select code sample

```
curl --request GET \  --url https://example.com/api/auth/v1/oauth/example/login
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/login_with_external_auth_provider/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/login_with_external_auth_provider/#path-parameters)

**provider**

required

string

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/login_with_external_auth_provider/#query-parameters)

**redirect\_uri**

string | null

**mfa\_redirect\_uri**

string | null

**response\_type**

One of:

-   [null](https://trailbase.io/api/operations/login_with_external_auth_provider/#tab-panel-11)

-   [string](https://trailbase.io/api/operations/login_with_external_auth_provider/#tab-panel-12)

null

**pkce\_code\_challenge**

string | null

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/login_with_external_auth_provider/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/login_with_external_auth_provider/#200)

Redirect.

---
Source: [Log in via external OAuth provider.](https://trailbase.io/api/operations/login_with_external_auth_provider/)

# Read record. | TrailBase

GET

/api/records/v1/{name}/subscribe/{record}

Select code sample

```
curl --request GET \  --url https://example.com/api/records/v1/example/subscribe/example
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/add_subscription_sse_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/add_subscription_sse_handler/#path-parameters)

**name**

required

string

**record**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/add_subscription_sse_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/add_subscription_sse_handler/#200)

Starts streaming changes to matching records via SSE/WebSocket

---
Source: [Read record.](https://trailbase.io/api/operations/add_subscription_sse_handler/)

# Create new record. | TrailBase

```
curl --request POST \  --url https://example.com/api/records/v1/example \  --header 'Content-Type: application/json' \  --data '"example"'
```

**name**

required

string

### Query Parameters

[Section titled “Query Parameters ”](https://trailbase.io/api/operations/create_record_handler/#query-parameters)

**redirect\_uri**

string | null

Redirect user to this address upon successful record creation. This only exists to support insertions via static HTML form actions.

We may want to have a different on-error redirect to better support the static HTML use-case.

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/create_record_handler/#request-body)

Media type application/json

##### Example generated

```
example
```

Ids of successfully created records.

Media type application/json

object

**ids**

required

Url-Safe base64 encoded ids of the newly created record.

Array<string>

##### Example generated

```
{  "ids": [    "example"  ]}
```

---
Source: [Create new record.](https://trailbase.io/api/operations/create_record_handler/)

# Delete record. | TrailBase

DELETE

/api/records/v1/{name}/{record}

Select code sample

```
curl --request DELETE \  --url https://example.com/api/records/v1/example/example
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/delete_record_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/delete_record_handler/#path-parameters)

**name**

required

string

**record**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/delete_record_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/delete_record_handler/#200)

Successful deletion.

---
Source: [Delete record.](https://trailbase.io/api/operations/delete_record_handler/)

# Read file associated with record. | TrailBase

GET

/api/records/v1/{name}/{record}/file/{column\_name}

You may prefer using the more general “files” (plural) handler below. Since using unique filenames does help with the content lifecycle, such as caching.

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/get_uploaded_file_from_record_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/get_uploaded_file_from_record_handler/#200)

File contents.

---
Source: [Read file associated with record.](https://trailbase.io/api/operations/get_uploaded_file_from_record_handler/)

# Read single file from list associated with record. | TrailBase

GET

/api/records/v1/{name}/{record}/files/{column\_name}/{file\_name}

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/get_uploaded_files_from_record_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/get_uploaded_files_from_record_handler/#200)

File contents.

---
Source: [Read single file from list associated with record.](https://trailbase.io/api/operations/get_uploaded_files_from_record_handler/)

# Retrieve json schema associated with given record api. | TrailBase

GET

/api/records/v1/{name}/schema

Select code sample

```
curl --request GET \  --url https://example.com/api/records/v1/example/schema
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/json_schema_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/json_schema_handler/#path-parameters)

**name**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/json_schema_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/json_schema_handler/#200)

JSON schema.

---
Source: [Retrieve json schema associated with given record api.](https://trailbase.io/api/operations/json_schema_handler/)

# Lists records matching the given filters | TrailBase

GET

/api/records/v1/{name}

Select code sample

```
curl --request GET \  --url https://example.com/api/records/v1/example
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/list_records_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/list_records_handler/#path-parameters)

**name**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/list_records_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/list_records_handler/#200)

Matching records.

---
Source: [Lists records matching the given filters](https://trailbase.io/api/operations/list_records_handler/)

# Read record. | TrailBase

GET

/api/records/v1/{name}/{record}

Select code sample

```
curl --request GET \  --url https://example.com/api/records/v1/example/example
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/read_record_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/read_record_handler/#path-parameters)

**name**

required

string

**record**

required

string

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/read_record_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/read_record_handler/#200)

Record contents.

Media type application/json

##### Example generated

```
example
```

---
Source: [Read record.](https://trailbase.io/api/operations/read_record_handler/)

# Update existing record. | TrailBase

PATCH

/api/records/v1/{name}/{record}

Select code sample

```
curl --request PATCH \  --url https://example.com/api/records/v1/example/example \  --header 'Content-Type: application/json' \  --data '"example"'
```

## Parameters

[Section titled “ Parameters ”](https://trailbase.io/api/operations/update_record_handler/#parameters)

### Path Parameters

[Section titled “Path Parameters ”](https://trailbase.io/api/operations/update_record_handler/#path-parameters)

**name**

required

string

**record**

required

string

## Request Body required

[Section titled “Request Body required ”](https://trailbase.io/api/operations/update_record_handler/#request-body)

Media type application/json

##### Example generated

```
example
```

## Responses

[Section titled “ Responses ”](https://trailbase.io/api/operations/update_record_handler/#responses)

### 200

[Section titled “200 ”](https://trailbase.io/api/operations/update_record_handler/#200)

Successful update.

---
Source: [Update existing record.](https://trailbase.io/api/operations/update_record_handler/)
