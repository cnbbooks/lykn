## Did We Ask? Did It Work? Was It There?

> **Design preview.** This is an application of the proposed generic
> types. The network adapter below belongs to the example application.
> The types describe completed responses, with scheduling left to the app.

A Lykn web app asks a REST server for campaign `C42`. The UI designer
would like to show “Create a campaign” if it doesn't exist. On Monday
morning the server goes down. Should everybody see “Create a campaign”?

```lisp,skip
(type Campaign
  (CampaignRecord :string id :string name :number budget))

(type ApiError
  Unauthorized
  Forbidden
  (NetworkFailure :string message)
  (InvalidResponse :number status :string message))
```

Let's give our REST adapter a very particular contract. A successful
lookup can report an absent resource. Authentication and permission
failures are errors. Only a response that the server documents as
*definitively absent* counts as absence. If it hides forbidden resources
behind the same HTTP status, the client cannot recover that distinction.

```lisp,skip
(func find-campaign
  :args (:string id)
  :returns (:Result (:Option :Campaign) :ApiError)
  :body (lookup-and-decode id))
```

Here `lookup-and-decode` stands for the app's adapter. It checks the
response and constructs a local campaign. A JSON object with plausible
field names still needs decoding. Imagine the following three answers,
one per request.

```lisp,skip
(Result:Ok (Option:Some (Campaign:CampaignRecord "C42" "Spring" 0)))
(Result:Ok Option:None)
(Result:Err ApiError:Forbidden)
```

Which one puts a zero on the screen? Which one offers to create a
campaign? Which one should send us to the access request form?

```lisp,skip
(func describe-lookup
  :args ((:Result (:Option :Campaign) :ApiError) response)
  :returns :string
  :body
  (match response
    ((Result:Ok answer)
      (match answer
        ((Option:Some campaign)
          (template campaign:name " — budget " campaign:budget))
        (Option:None "Create a campaign")))
    ((Result:Err problem)
      (match problem
        (ApiError:Unauthorized "Sign in")
        (ApiError:Forbidden "Request access")
        ((ApiError:NetworkFailure message) (template "Try again. " message))
        ((ApiError:InvalidResponse status message)
          (template "Bad response. " status " " message))))))
```

A budget of zero belongs to a perfectly real campaign. The second
response is the only one that invites creation. Try returning just
`(:Option :Campaign)` from `find-campaign`. Where would you put “Request
access” without losing the distinction?

### Then somebody adds a cache

Suppose we cache answers, including failures, for a short time. There's
one more question to ask *before* looking at the answer. Do we have an
entry at all?

```lisp,skip
(bind (:Option (:Result (:Option :Campaign) :ApiError))
      cached Option:None)
```

| Cache entry, in shorthand | What the app knows |
| --- | --- |
| `None` | No cached answer. Ask the server. |
| `Some (Err error)` | The last attempt failed. Apply the retry policy. |
| `Some (Ok None)` | The lookup succeeded and found nothing. |
| `Some (Ok (Some campaign))` | The lookup succeeded and found a campaign. |

The two occurrences of `None` are doing completely different jobs.
If you collapse them, a cached negative answer becomes a cache miss.
Open that page a hundred times and you'll ask the server the very
question you took the trouble to cache.

### Give waiting a name

A cache can get by with those four rows. A screen needs to know when a
request is in flight. If `cached` is empty, should it show the Search
button or the spinner? We haven't given it enough information.

```lisp,skip
(type (RemoteData T E)
  NotRequested
  Loading
  (Loaded :T value)
  (Failed :E error))

(bind (:RemoteData (:Option :Campaign) :ApiError)
      campaign-state RemoteData:NotRequested)
(bind (:RemoteData (:Option :Customer) :ApiError)
      customer-state RemoteData:Loading)
```

Try sketching the screen for `RemoteData:Loading` and for
`(RemoteData:Loaded Option:None)`. If you drew a spinner for one and an
empty state for the other, you've just used the type to make a design
decision. The customer screen can reuse that decision, as can screens
for offers, activations or webhooks. A screen whose
successful request *always* returns a campaign could use
`(:RemoteData :Campaign :ApiError)` and drop the empty state altogether.

An outer *perhaps* was exactly right for the cache. The screen's outer
question had four answers. Naming those answers made the UI easier to read.
