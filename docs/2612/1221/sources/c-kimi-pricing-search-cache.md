# Search results for "kimi-k3.2-flash cache write price 5m 1h"

## 1M context and TTL caching

Source: https://platform.kimi.ai/docs/guide/kimi-k3-2-flash-quickstart#1m-context-and-ttl-caching
Path: /guide/kimi-k3-2-flash-quickstart
Score: 0.9919

#### 1M context and TTL caching

Context caching is automatic for regular model requests — no manual cache creation: once an eligible prefix is written to the cache, hits are billed at the cached-input price, and each write incurs a one-time charge. TTL supports two values, `5m` (default) and `1h`; choose one based on your request interval — the default `5m` is enough for rapid back-and-forth, while workloads with gaps over 5 minutes should pass `prompt_cache_options.ttl` to select the `1h` tier and avoid repeated writes after expiration. The cache is stored in blocks; any partial block that does not fill a whole block cannot be written to the cache and is billed as a cache miss.

```python theme={null}
from pathlib import Path

knowledge: str = Path("knowledge-base.md").read_text(encoding="utf-8")

for question in ["Summarize the key conclusions.", "List three implementation risks."]:
    completion = client.chat.completions.create(
        model="kimi-k3.2-flash",
        messages=[
            {"role": "system", "content": knowledge},
            {"role": "user", "content": question},
        ],
    )
    print(completion.choices[0].message.content)
```

For help choosing a TTL, improving hit rates, and verifying usage, see [Context Caching](/guide/context-caching).

## 1M context and TTL caching

Source: https://platform.kimi.ai/docs/guide/kimi-k3-quickstart#1m-context-and-ttl-caching
Path: /guide/kimi-k3-quickstart
Score: 0.9178

#### 1M context and TTL caching

Context caching is automatic for regular model requests — no manual cache creation: once an eligible prefix is written to the cache, hits are billed at the cached-input price, and each write incurs a one-time charge. TTL supports two values, `5m` (default) and `1h`; choose one based on your request interval — the default `5m` is enough for rapid back-and-forth, while workloads with gaps over 5 minutes should pass `prompt_cache_options.ttl` to select the `1h` tier and avoid repeated writes after expiry. The cache is stored in blocks; any partial block that does not fill a whole block cannot be written to the cache and is billed as a cache miss.

```python theme={null}
from pathlib import Path

knowledge: str = Path("knowledge-base.md").read_text(encoding="utf-8")

for question in ["Summarize the key conclusions.", "List three implementation risks."]:
    completion = client.chat.completions.create(
        model="kimi-k3",
        messages=[
            {"role": "system", "content": knowledge},
            {"role": "user", "content": question},
        ],
    )
    print(completion.choices[0].message.content)
```

For help choosing a TTL, improving hit rates, and verifying usage, see [Context Caching](/guide/context-caching).

## 1M context and TTL caching

Source: https://platform.kimi.ai/docs/guide/kimi-k3-1-pro-quickstart#1m-context-and-ttl-caching
Path: /guide/kimi-k3-1-pro-quickstart
Score: 0.9104

#### 1M context and TTL caching

Context caching is automatic for regular model requests — no manual cache creation: once an eligible prefix is written to the cache, hits are billed at the cached-input price, and each write incurs a one-time charge. TTL supports two values, `5m` (default) and `1h`; choose one based on your request interval — the default `5m` is enough for rapid back-and-forth, while workloads with gaps over 5 minutes should pass `prompt_cache_options.ttl` to select the `1h` tier and avoid repeated writes after expiry. The cache is stored in blocks; any partial block that does not fill a whole block cannot be written to the cache and is billed as a cache miss.

```python theme={null}
from pathlib import Path

knowledge: str = Path("knowledge-base.md").read_text(encoding="utf-8")

for question in ["Summarize the key conclusions.", "List three implementation risks."]:
    completion = client.chat.completions.create(
        model="kimi-k3.1-pro",
        messages=[
            {"role": "system", "content": knowledge},
            {"role": "user", "content": question},
        ],
    )
    print(completion.choices[0].message.content)
```

For help choosing a TTL, improving hit rates, and verifying usage, see [Context Caching](/guide/context-caching).

## Pricing

Source: https://platform.kimi.ai/docs/guide/context-caching#pricing
Path: /guide/context-caching
Score: 0.8303

#### Pricing

Cache Write is billed as a separate item. For `kimi-k3.1-pro`, the cache-related prices are:

| Billing item             | Price per 1M tokens | Description                                                                                                       |
| ------------------------ | ------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Input (cache miss)       | \$2.00              | The portion of a request that misses the cache (billed per request)                                               |
| Cache Write (`5m`)       | \$2.00              | Charged once when the prefix is first written; valid for 5 minutes, and each hit resets the validity to 5 minutes |
| Cache Write (`1h`)       | \$4.00              | Charged once when the prefix is first written; valid for 1 hour, and each hit resets the validity to 1 hour       |
| Cached Input (cache hit) | \$0.20              | The portion of a request served from cache (billed per request)                                                   |

For the complete prices of other models and billing items, see [Model Inference Pricing](/pricing/chat).

Cache costs come down to two points:

* **Total cost stays the same**: splitting out Cache Write makes billing transparent. The write cost was already included in the input price, so existing requests cost the same overall.
* **Every hit saves money**: cached input costs one-tenth of uncached input. For `kimi-k3.1-pro`, the hit portion is billed as Cached Input (\$0.20 per 1M tokens), saving \$1.80 per 1M tokens on each hit.

## Context Caching (Cache Write)

Source: https://platform.kimi.ai/docs/api/chat#context-caching-cache-write
Path: /api/chat
Score: 0.7725

Create a chat completion request. The model generates a response based on the provided message list.

<Accordion title="Content Field Description">
  The `content` field supports the following two forms:

  **Plain text string**

  ```json theme={null}
  { "content": "Hello" }
  ```

  **Array of objects** (for multimodal input)

  Each element in the array is distinguished by the `type` field:

  ```json theme={null}
  {
      "content": [
          { "type": "text", "text": "Describe this image" },
          { "type": "image_url", "image_url": { "url": "data:image/png;base64,..." } },
          { "type": "video_url", "video_url": { "url": "data:video/mp4;base64,..." } }
      ]
  }
  ```

  `image_url` and `video_url` also support passing a string directly, equivalent to the `url` field in object form:

  ```json theme={null}
  { "type": "image_url", "image_url": "data:image/png;base64,..." }
  ```

  #### Parameter Description

  Each element in the array has the following fields:

  | Parameter   | Required                       | Description                                                                             | Type                                       |
  | ----------- | ------------------------------ | --------------------------------------------------------------------------------------- | ------------------------------------------ |
  | `type`      | required                       | Content type                                                                            | `"text"` \| `"image_url"` \| `"video_url"` |
  | `text`      | required when `type=text`      | Text content                                                                            | string                                     |
  | `image_url` | required when `type=image_url` | For transmitting images. Supports object form `{"url": "..."}` or a URL string directly | object \| string                           |
  | `video_url` | required when `type=video_url` | For transmitting videos. Supports object form `{"url": "..."}` or a URL string directly | object \| string                           |

  When `image_url` is passed as an object, its fields are:

  | Parameter | Required | Description                                            | Type   |
  | --------- | -------- | ------------------------------------------------------ | ------ |
  | `url`     | required | Image content specified via base64 encoding or file id | string |

  When `video_url` is passed as an object, its fields are:

  | Parameter | Required | Description                                                                                     | Type   |
  | --------- | -------- | ----------------------------------------------------------------------------------------------- | ------ |
  | `url`     | required | Video content specified via base64 encoding or file id, for example `data:video/mp4;base64,...` | string |

  <Note>
    Both the object form (`url` field) and the string shorthand support the following formats:

    * Base64 encoding: `data:image/png;base64,...` or `data:video/mp4;base64,...`
    * File reference: `ms://<file_id>`

    See [Use the Kimi Vision Model](/guide/use-kimi-vision-model).
  </Note>

  #### Usage Example

  <CodeGroup>
    ```python python expandable theme={null}
    import os
    import base64

    from openai import OpenAI
    from openai.types.chat import ChatCompletion

    client: OpenAI = OpenAI(
        api_key=os.environ.get("MOONSHOT_API_KEY"),
        base_url="https://api.moonshot.ai/v1",
    )

    # Encode the image to base64
    with open("your_image_path", "rb") as f:
        img_base: str = base64.b64encode(f.read()).decode("utf-8")

    response: ChatCompletion = client.chat.completions.create(
        model="kimi-k3.1-pro",
        messages=[
            {
                "role": "user",
                "content": [
                    {
                        "type": "image_url",
                        "image_url": {
                            "url": f"data:image/jpeg;base64,{img_base}",
                        },
                    },
                    {
                        "type": "text",
                        "text": "Describe this image",
                    },
                ],
            }
        ],
    )
    print(response.choices[0].message.content)
    ```

    ```bash curl expandable theme={null}
    curl https://api.moonshot.ai/v1/chat/completions \
        -H "Content-Type: application/json" \
        -H "Authorization: Bearer $MOONSHOT_API_KEY" \
        -d '{
            "model": "kimi-k3.1-pro",
            "messages": [
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": "data:image/jpeg;base64,/9j/4AAQ..."
                            }
                        },
                        {
                            "type": "text",
                            "text": "Describe this image"
                        }
                    ]
                }
            ]
        }'
    ```

    ```javascript node.js expandable theme={null}
    const fs = require("fs");
    const OpenAI = require("openai");

    const client = new OpenAI({
        apiKey: process.env.MOONSHOT_API_KEY,
        baseURL: "https://api.moonshot.ai/v1",
    });

    async function main() {
        // Encode the image to base64
        const imgBase = fs.readFileSync("your_image_path").toString("base64");

        const response = await client.chat.completions.create({
            model: "kimi-k3.1-pro",
            messages: [
                {
                    role: "user",
                    content: [
                        {
                            type: "image_url",
                            image_url: {
                                url: `data:image/jpeg;base64,${imgBase}`,
                            },
                        },
                        {
                            type: "text",
                            text: "Describe this image",
                        },
                    ],
                },
            ],
        });
        console.log(response.choices[0].message.content);
    }

    main();
    ```
  </CodeGroup>
</Accordion>

<Accordion title="Response Format">
  ### Non-streaming Response

  ```json theme={null}
  {
      "id": "chatcmpl-6adb0d430e590c70159c6ca1",
      "object": "chat.completion",
      "created": 1792740680,
      "model": "kimi-k3.1-pro",
      "choices": [
          {
              "index": 0,
              "message": {
                  "content": "1 + 1 = 2",
                  "role": "assistant",
                  "reasoning_content": "The user is asking a very simple math question: \"What is 1+1?\"\n\nThis is as basic as it gets. The answer is 2. There's no need for any elaborate explanation, headers, bullet points, or lengthy response. A simple, direct answer is appropriate here.\n\nI could just say \"2\" or \"1+1 = 2\" — keeping it brief and conversational since this is a casual chat context."
              },
              "finish_reason": "stop"
          }
      ],
      "usage": {
          "completion_tokens": 112,
          "prompt_tokens": 373,
          "total_tokens": 485,
          "completion_tokens_details": {
              "reasoning_tokens": 90
          },
          "prompt_tokens_details": {
              "cache_write_tokens": 256
          }
      }
  }
  ```

  ### Streaming Response

  Set `stream=true` and `stream_options.include_usage=true`. Reasoning arrives in `reasoning_content`, followed by the answer in `content`. The final usage chunk has `choices: []` and reports totals in the top-level `usage`.

  ```text theme={null}
  data: {"id":"chatcmpl-6adb0ef47c3c1358b6a07603","object":"chat.completion.chunk","created":1792741110,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  data: {"id":"chatcmpl-6adb0ef47c3c1358b6a07603","object":"chat.completion.chunk","created":1792741110,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"reasoning_content":"The"},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  ...

  data: {"id":"chatcmpl-6adb0ef47c3c1358b6a07603","object":"chat.completion.chunk","created":1792741110,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"content":"1"},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  ...

  data: {"id":"chatcmpl-6adb0ef47c3c1358b6a07603","object":"chat.completion.chunk","created":1792741110,"model":"kimi-k3.1-pro","choices":[],"usage":{"prompt_tokens":373,"completion_tokens":93,"total_tokens":466,"completion_tokens_details":{"reasoning_tokens":71},"prompt_tokens_details":{"cache_write_tokens":256}}}

  data: [DONE]
  ```

  <Note>
    The model name in the response example will be returned based on the model parameter in the request. When using the `kimi-k3.1-pro` model, the `"model"` field in the response will show `"kimi-k3.1-pro"`.
  </Note>
</Accordion>

<Accordion title="Context Caching (Cache Write)">
  Cache Write is supported by `kimi-k3.1-pro`, `kimi-k3.1-pro-highspeed`, and `kimi-k3`. The Kimi API automatically enables context caching for repeated request prefixes; cached portions are billed at a lower price and respond faster. Use `prompt_cache_options` to control cache write behavior:

  | Parameter                   | Type             | Description                                                                                                   |
  | --------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------- |
  | `prompt_cache_options`      | object           | Context cache write options. When omitted, cache write is enabled by default (`5m` tier)                      |
  | `prompt_cache_options.mode` | `"implicit"`     | Cache write mode. Only `implicit` is supported: automatically writes the request prefix to the cache          |
  | `prompt_cache_options.ttl`  | `"5m"` \| `"1h"` | Lifetime of the written cache. Only `5m` and `1h` are supported (default `5m`); the two tiers are independent |

  ```json theme={null}
  {
      "model": "kimi-k3.1-pro",
      "messages": [{"role": "user", "content": "Hello"}],
      "prompt_cache_options": { "mode": "implicit", "ttl": "1h" }
  }
  ```

  **Behavior**

  * The cache is isolated per organization (org); caches are never shared across organizations.
  * When a request with the same prefix hits the cache within its lifetime, the cache entry is refreshed with its original TTL. Cache hits are billed only at the cache read price, with no additional cache write charge.
  * Cache writes are billed by TTL; see [Pricing](/pricing/chat) for details.
  * Manual cache clearing is not supported; cached prefixes expire automatically after at least 5 minutes of inactivity.
  * Explicit cache breakpoints are not supported: the request is rejected (HTTP 400) if `prompt_cache_breakpoint` appears in `content`.

  **Usage fields**

  `usage.prompt_tokens` is always the total number of input tokens. Its internal breakdown is returned in `prompt_tokens_details`:

  | Field                                            | Description                                               |
  | ------------------------------------------------ | --------------------------------------------------------- |
  | `usage.prompt_tokens_details.cached_tokens`      | Tokens served from the cache (cache read)                 |
  | `usage.prompt_tokens_details.cache_write_tokens` | Tokens written to the cache by this request (cache write) |

  `cached_tokens`, `cache_write_tokens`, and the uncached remainder are mutually exclusive and sum to `prompt_tokens`; the uncached remainder = `prompt_tokens` − `cached_tokens` − `cache_write_tokens`.

  In the non-streaming response above, the input is 373 tokens, including 256 cache-write tokens; output is 112 tokens, for a total of 373 + 112 = 485 tokens. Cache reads and writes are already included in `prompt_tokens`; output includes both reasoning and answer tokens. Do not count these tokens twice.

  For streaming requests, the full cache read/write breakdown is only returned in the `usage` field of the final chunk (set `stream_options.include_usage=true`). The Chat Completions response does not echo the applied mode/ttl (unlike the Responses API); keep track of the values used at request time.

  <Note>
    For the mechanism behind automatic context caching, see the [Context Caching guide](/guide/context-caching).
  </Note>
</Accordion>

<Accordion title="Multi-turn Conversations">
  The Kimi API is stateless and does not retain conversation history. To implement multi-turn dialogue, append the previous assistant reply (and any tool results, if applicable) back into the `messages` array before sending the next request.

  ```python theme={null}
  messages = [
      {"role": "system", "content": "You are Kimi."},
      {"role": "user", "content": "Hello, my name is Li Lei."}
  ]

  completion = client.chat.completions.create(model="kimi-k3.1-pro", messages=messages)
  reply = completion.choices[0].message

  # Preserve the full assistant reply, including reasoning_content and any tool_calls
  messages.append(reply.model_dump(exclude_none=True))
  messages.append({"role": "user", "content": "What is 1+1?"})

  completion = client.chat.completions.create(model="kimi-k3.1-pro", messages=messages)
  print(completion.choices[0].message.content)
  ```

  When the conversation history grows too long, retain only the most recent messages or compress earlier turns to avoid exceeding the model's context limit.

  <Note>
    See [Engage in Multi-turn Conversations](/guide/engage-in-multi-turn-conversations-using-kimi-api) for details.
  </Note>
</Accordion>

<Accordion title="JSON Mode">
  Use the `response_format` parameter to constrain the model output format:

  * `{"type": "text"}` (default): plain text output
  * `{"type": "json_object"}`: forces a valid JSON Object output
  * `{"type": "json_schema", "json_schema": {...}}`: outputs structured data according to the given JSON Schema (Structured Output)

  When using `json_object`, **you must explicitly describe the expected JSON fields and types in the system prompt or user prompt**, otherwise the model may produce unexpected results.

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "messages": [
      {"role": "system", "content": "Please output JSON containing title, author, and summary fields."},
      {"role": "user", "content": "Summarize this article: Recursion solves problems by breaking them into smaller instances of the same problem, with a base case that ends the calls."}
    ],
    "response_format": {"type": "json_object"}
  }
  ```

  <Note>
    See [Use the JSON Mode Feature of Kimi API](/guide/use-json-mode-feature-of-kimi-api) for details.
  </Note>
</Accordion>

<Accordion title="Tool Use">
  Pass external tools defined as JSON Schema via the `tools` parameter. The model can decide to invoke them when appropriate.

  **Request example**

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "messages": [{"role": "user", "content": "What is the weather in Beijing today?"}],
    "tools": [
      {
        "type": "function",
        "function": {
          "name": "get_weather",
          "description": "Get the weather for a given city",
          "parameters": {
            "type": "object",
            "properties": {
              "city": {"type": "string", "description": "City name"}
            },
            "required": ["city"]
          }
        }
      }
    ]
  }
  ```

  **`tool_calls` in the response**

  When `finish_reason` is `"tool_calls"`, the model returns a `tool_calls` array containing `id`, `function.name`, and `function.arguments`:

  ```json theme={null}
  {
    "choices": [{
      "message": {
        "role": "assistant",
        "content": "",
        "reasoning_content": "The user is asking about the weather in Beijing today. I have a tool available called `get_weather` that can get the weather for a given city. Let me use it to find the weather in Beijing.",
        "tool_calls": [
          {
            "id": "get_weather_0_4d9e2559",
            "type": "function",
            "function": {
              "arguments": "{\"city\":\"Beijing\"}",
              "name": "get_weather"
            }
          }
        ]
      },
      "finish_reason": "tool_calls"
    }]
  }
  ```

  **Submitting tool execution results**

  After executing the tool locally, first append the complete assistant message from the response (including `reasoning_content` and `tool_calls`) unchanged to the original request's `messages`, then append the tool result below. The `tool_call_id` must match the tool-call `id` in the assistant message:

  ```json theme={null}
  {"role": "tool", "tool_call_id": "get_weather_0_4d9e2559", "content": "Sunny, 25°C"}
  ```

  <Note>
    See [Use the Kimi API to Complete Tool Calls](/guide/use-kimi-api-to-complete-tool-calls) for details.
  </Note>
</Accordion>

<Accordion title="Thinking Mode and Preserved Thinking">
  The Kimi K3 series always enables thinking and Preserved Thinking, and uses the top-level `reasoning_effort` field (`"low"`, `"high"`, or `"max"`; default `"max"`). It does not use the `thinking` parameter.

  **Request parameters for Kimi K2.6 and Kimi K2.7 Code**

  | Parameter       | `kimi-k2.6`                                                                                                            | `kimi-k2.7-code` and `kimi-k2.7-code-highspeed`                                                                                                      |
  | --------------- | ---------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
  | `thinking.type` | Defaults to `"enabled"`. Pass `"disabled"` to turn off thinking.                                                       | Only `"enabled"` is supported. Passing `"disabled"` returns an error.                                                                                |
  | `thinking.keep` | Defaults to `null`, which discards `reasoning_content` from previous turns. Pass `"all"` to enable Preserved Thinking. | The model preserves `reasoning_content` from previous turns whether you omit this field, pass `null`, or pass `"all"`. Other values return an error. |

  **Response fields**

  In non-streaming responses, `choices[0].message` contains:

  | Field               | Description                                                     |
  | ------------------- | --------------------------------------------------------------- |
  | `content`           | Final answer                                                    |
  | `reasoning_content` | Reasoning process (returned only when thinking mode is enabled) |

  ```json theme={null}
  {
    "choices": [{
      "message": {
        "role": "assistant",
        "content": "1 + 1 = 2",
        "reasoning_content": "The user is asking a very simple math question: \"What is 1+1?\"\n\nThis is as basic as it gets. The answer is 2. There's no need for any elaborate explanation, headers, bullet points, or lengthy response. A simple, direct answer is appropriate here.\n\nI could just say \"2\" or \"1+1 = 2\" — keeping it brief and conversational since this is a casual chat context."
      }
    }]
  }
  ```

  <Warning>
    When Preserved Thinking is enabled, pass the `reasoning_content` from previous `assistant` messages back in `messages` without changes to preserve the reasoning context.
  </Warning>

  <Note>
    See [Use Thinking Mode](/guide/use-thinking-models) for details.
  </Note>
</Accordion>

<Accordion title="Streaming">
  Set `stream: true` to enable streaming output. The model returns content incrementally in Server-Sent Events (SSE) format. Recommended for scenarios requiring real-time feedback, such as chat, code generation, and long text output.

  ```python theme={null}
  completion = client.chat.completions.create(
      model="kimi-k3.1-pro",
      messages=[{"role": "user", "content": "Explain what recursion is."}],
      stream=True,
      stream_options={"include_usage": True},
  )

  for chunk in completion:
      if chunk.usage is not None:
          print("\nusage:", chunk.usage.model_dump())
      if not chunk.choices:
          continue
      delta = chunk.choices[0].delta
      reasoning: str = getattr(delta, "reasoning_content", None) or ""
      if reasoning:
          print(reasoning, end="")
      if delta.content:
          print(delta.content, end="")
  ```

  **SSE Response Format**

  Each line starts with `data:`, followed by a JSON object. Receive `delta.reasoning_content` before `delta.content`; `finish_reason="stop"` marks the end of generation. The subsequent usage chunk has empty `choices` and reports usage at the top level:

  ```text theme={null}
  data: {"id":"chatcmpl-6adb0efaa6c470a707811b01","object":"chat.completion.chunk","created":1792741114,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  data: {"id":"chatcmpl-6adb0efaa6c470a707811b01","object":"chat.completion.chunk","created":1792741114,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"reasoning_content":"The"},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  ...

  data: {"id":"chatcmpl-6adb0efaa6c470a707811b01","object":"chat.completion.chunk","created":1792741114,"model":"kimi-k3.1-pro","choices":[{"index":0,"delta":{"content":"#"},"finish_reason":null}],"system_fingerprint":"fpv0_e7278693"}

  ...

  data: {"id":"chatcmpl-6adb0efaa6c470a707811b01","object":"chat.completion.chunk","created":1792741114,"model":"kimi-k3.1-pro","choices":[],"usage":{"prompt_tokens":90,"completion_tokens":1524,"total_tokens":1614,"completion_tokens_details":{"reasoning_tokens":1007},"prompt_tokens_details":{"cache_write_tokens":0}}}

  data: [DONE]
  ```

  **`stream_options`**

  Use `stream_options: {"include_usage": true}` to receive an additional `usage` field in the last chunk (before `data: [DONE]`), showing the token consumption of the request:

  ```python theme={null}
  stream=True,
  stream_options={"include_usage": True}
  ```

  <Note>
    See [Utilize the Streaming Output Feature of Kimi API](/guide/utilize-the-streaming-output-feature-of-kimi-api) for details.
  </Note>
</Accordion>

<Accordion title="Partial Mode">
  Partial Mode (Prefill) allows you to prefill an output prefix in the last assistant message of `messages`, guiding the model to continue generation in the format or direction you expect.

  **How to Enable**

  Append an `role="assistant"` message at the end of the `messages` array, and set `partial: true`:

  ````python theme={null}
  completion = client.chat.completions.create(
      model="kimi-k3.1-pro",
      messages=[
          {"role": "user", "content": "Implement quicksort in Python."},
          {"role": "assistant", "content": "```python\n", "partial": True}
      ]
  )
  ````

  The model continues after the prefilled code-block prefix. The returned `content` excludes that prefix.

  **Common Use Cases**

  * Force the model to start with a specific format (e.g., JSON's `{` or a Markdown code-block prefix)
  * Maintain role name prefixes in role-play scenarios (combined with the `name` field)
  * When `finish_reason="length"` and answer content exists, use the generated content as the prefix and pass back the original `reasoning_content` to continue

  <Warning>
    Do not mix Partial Mode with `response_format={"type": "json_object"}`, as this may lead to unexpected model responses. To guide JSON output, use [Structured Output](/guide/response_format) directly, or set `partial: true` and prefill `{` separately.
  </Warning>

  <Note>
    See [Use the Partial Mode Feature of Kimi API](/guide/use-partial-mode-feature-of-kimi-api) for details.
  </Note>
</Accordion>

## Context Caching (Cache Write)

Source: https://platform.kimi.ai/docs/api/responses#context-caching-cache-write
Path: /api/responses
Score: 0.7541

<Accordion title="Examples">
  <CodeGroup>
    ```python Python theme={null}
    import os

    from openai import OpenAI

    client = OpenAI(
        api_key=os.environ["MOONSHOT_API_KEY"],
        base_url="https://api.moonshot.ai/v1",
    )

    response = client.responses.create(
        model="kimi-k3.1-pro",
        instructions="You are Kimi, an AI assistant provided by Moonshot AI.",
        input="Explain context caching in one sentence.",
    )

    print(response.output_text)
    ```

    ```javascript Node.js theme={null}
    import OpenAI from "openai";

    const client = new OpenAI({
        apiKey: process.env.MOONSHOT_API_KEY,
        baseURL: "https://api.moonshot.ai/v1",
    });

    const response = await client.responses.create({
        model: "kimi-k3.1-pro",
        instructions: "You are Kimi, an AI assistant provided by Moonshot AI.",
        input: "Explain context caching in one sentence.",
    });

    console.log(response.output_text);
    ```

    ```bash cURL theme={null}
    curl https://api.moonshot.ai/v1/responses \
        --header "Content-Type: application/json" \
        --header "Authorization: Bearer $MOONSHOT_API_KEY" \
        --data '{
            "model": "kimi-k3.1-pro",
            "instructions": "You are Kimi, an AI assistant provided by Moonshot AI.",
            "input": "Explain context caching in one sentence."
        }'
    ```
  </CodeGroup>
</Accordion>

<Accordion title="Tool Use">
  `tools` supports four tool types: `function`, `namespace`, `custom` (only `apply_patch`), and `web_search`. Other types are not supported. The first three run on your side: the model returns a call request, you execute it and send the result back. `web_search` runs on the server side, with nothing for you to handle.

  **Function calling**

  Pass functions defined with JSON Schema through `tools`, and the model decides when to call them:

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "input": "What is the weather in Beijing today?",
    "tools": [
      {
        "type": "function",
        "name": "get_weather",
        "description": "Get the weather for a city",
        "parameters": {
          "type": "object",
          "properties": {
            "city": {"type": "string", "description": "City name"}
          },
          "required": ["city"]
        }
      }
    ]
  }
  ```

  When the model decides to call a function, `output` contains a `function_call` item whose `arguments` is a JSON string:

  ```json theme={null}
  {
    "type": "function_call",
    "id": "fc_IrcmDq5JNO0JhWdEpsuZnL9J",
    "status": "completed",
    "call_id": "get_weather_0",
    "name": "get_weather",
    "arguments": "{\"city\":\"Beijing\"}"
  }
  ```

  After running it locally, append the previous `output` to `input` as is, followed by a `function_call_output` item (its `call_id` must match the `function_call`), and send the next request:

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "input": [
      {"type": "message", "role": "user", "content": "What is the weather in Beijing today?"},
      {"type": "function_call", "call_id": "get_weather_0", "name": "get_weather", "arguments": "{\"city\":\"Beijing\"}"},
      {"type": "function_call_output", "call_id": "get_weather_0", "output": "Sunny, 25°C"}
    ],
    "tools": [
      {
        "type": "function",
        "name": "get_weather",
        "description": "Get the weather for a city",
        "parameters": {
          "type": "object",
          "properties": {
            "city": {"type": "string", "description": "City name"}
          },
          "required": ["city"]
        }
      }
    ]
  }
  ```

  **Web search**

  Add `{"type": "web_search"}` to `tools`. The server first decides from the input whether a search is needed, then runs it and injects the results into the model context, and the model answers from those results:

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "input": "What are the top news stories today?",
    "tools": [
      {"type": "web_search"}
    ]
  }
  ```

  When a search ran, a `web_search_call` item appears at the front of `output`. Add `web_search_call.action.sources` to `include` to get the web pages the search hit:

  ```json theme={null}
  {
    "type": "web_search_call",
    "id": "ws_dackjbcdo9rs73fo3oig",
    "status": "completed",
    "action": {
      "type": "search",
      "query": "top news September 3 2026",
      "sources": [
        {"type": "url", "url": "https://example.com/news/1", "title": "News headline"}
      ]
    }
  }
  ```

  Each executed search is billed per call (\$0.005 per call, same price for image search); no charge applies if the model does not trigger a search. See [WebSearch Pricing](/pricing/websearch) for details.
</Accordion>

<Accordion title="Context Caching (Cache Write)">
  The Kimi API automatically enables context caching for repeated request prefixes; cached portions are billed at a lower price and respond faster. Use `prompt_cache_options` to control cache write behavior:

  | Parameter                   | Type             | Description                                                                                                   |
  | --------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------- |
  | `prompt_cache_options`      | object           | Context cache write options. When omitted, cache write is enabled by default (`5m` tier)                      |
  | `prompt_cache_options.mode` | `"implicit"`     | Cache write mode. Only `implicit` is supported: automatically writes the request prefix to the cache          |
  | `prompt_cache_options.ttl`  | `"5m"` \| `"1h"` | Lifetime of the written cache. Only `5m` and `1h` are supported (default `5m`); the two tiers are independent |

  ```json theme={null}
  {
    "model": "kimi-k3.1-pro",
    "input": "Hello",
    "prompt_cache_options": { "mode": "implicit", "ttl": "1h" }
  }
  ```

  When `prompt_cache_options` is omitted, cache write is automatically enabled (`5m` tier). The top-level `prompt_cache_options` in the response echoes the options actually applied by the server; refer to the returned value.

  **Behavior**

  * The cache is isolated per organization (org); caches are never shared across organizations.
  * When a request with the same prefix hits the cache within its lifetime, the cache entry is refreshed with its original TTL. Cache hits are billed only at the cache read price, with no additional cache write charge.
  * Cache writes are billed by TTL; see [Pricing](/pricing/chat) for details.
  * Manual cache clearing is not supported; cached prefixes expire automatically after at least 5 minutes of inactivity.
  * Explicit cache breakpoints are not supported: the request is rejected (HTTP 400) if `prompt_cache_breakpoint` appears in `content`.

  **Usage fields**

  `usage.input_tokens` is always the total number of input tokens. Its internal breakdown is returned in `input_tokens_details`:

  | Field                                           | Description                                               |
  | ----------------------------------------------- | --------------------------------------------------------- |
  | `usage.input_tokens_details.cached_tokens`      | Tokens served from the cache (cache read)                 |
  | `usage.input_tokens_details.cache_write_tokens` | Tokens written to the cache by this request (cache write) |

  `cached_tokens`, `cache_write_tokens`, and the uncached remainder are mutually exclusive and sum to `input_tokens`; the uncached remainder = `input_tokens` − `cached_tokens` − `cache_write_tokens`.

  <Note>
    For the mechanism behind automatic context caching, see the [Context Caching guide](/guide/context-caching).
  </Note>
</Accordion>

## How is Kimi K3.1 Pro billed?

Source: https://platform.kimi.ai/docs/guide/account-and-payments#how-is-kimi-k3-1-pro-billed
Path: /guide/account-and-payments
Score: 0.7094

<AccordionGroup>
  <Accordion title="How do I top up my account?">
    * Individual users: Go to the user top-up page and complete an online payment. Online top-ups support WeChat Pay and Alipay QR code payments. After the payment succeeds, your account tier will be adjusted based on your accumulated top-up amount.
    * Business users: Please contact the Kimi sales team or follow the payment methods supported in your account. Supported options may include online payment or bank transfer, depending on your account region and billing setup. After the payment is received, your account tier will be adjusted based on your accumulated top-up amount.
  </Accordion>

  <Accordion title="How do I control costs and set a spending limit?">
    When using large models for code generation, the model may need multiple attempts to produce the expected code because of the randomness and complexity of generation. Programming tools may automatically perform multiple rounds of retries and calls, which can cause token usage to grow quickly. To better control costs and improve the usage experience, we recommend the following:

    * **Budget control**
      * **Set a daily spending limit**: Before use, go to [Kimi Open Platform project settings](https://platform.kimi.ai/console/projects/settings) and configure a project daily spending budget. Once the budget limit is reached, the system will automatically reject all API requests under that project. Note that due to billing latency, the limit may take about 10 minutes to take effect. For setup instructions, see [Manage Your Organization in the Console](/guide/org-best-practice).
      * **Balance alerts**: We recommend enabling account balance alerts. When your account balance falls below the preset amount, the system will notify you so you can top up in time.
    * **Usage recommendations**
      * Start with a short context and a clear prompt for testing, then gradually add the complete business context.
      * **Continuous monitoring**: Keep monitoring your programming tool while it is running, handle abnormal situations promptly, and avoid unnecessary resource consumption caused by infinite loops or excessive retries.
      * **Model selection**: If cost is a concern, you can use the `kimi-k3.1-pro` model.
  </Accordion>

  <Accordion title="How is Kimi K3.1 Pro billed?">
    Kimi K3.1 Pro offers a 1M-token context and uses flat pay-as-you-go pricing — there is no tiering by context length. Billable items include cache writes (with separate TTL 5min and TTL 1h tiers), input (with separate rates for cache hits and misses), and output, all billed at uniform per-token prices. See [Kimi K3.1 Pro pricing](/pricing/chat).
  </Accordion>

  <Accordion title="How do I increase my API rate limits?">
    To ensure fair resource allocation and prevent abuse, rate limits are currently based on the account's accumulated top-up amount. For higher limits, please submit the [rate limit increase form](https://www.kimi.ai/contact-sales). For more details, see the [Top-up and Rate Limits](https://platform.kimi.ai/docs/pricing/limits) page.
  </Accordion>

  <Accordion title="Are dedicated products and services available for business customers?">
    * The Kimi sales team can provide additional resources and support for business customers using the Kimi API. Please fill out the form at [https://www.kimi.ai/contact-sales](https://www.kimi.ai/contact-sales) to contact sales.
    * Kimi Assistant now offers Kimi Business membership benefits. Visit [https://www.kimi.ai/membership/pricing](https://www.kimi.ai/membership/pricing) to subscribe online.
  </Accordion>

  <Accordion title="How do I request an invoice?">
    * The platform supports issuing invoices based on either consumed amount or top-up amount. Please submit an invoice request online in [Invoice Management](https://platform.kimi.ai/console/invoice).
    * Supported invoice titles and requirements may vary by account type and billing setup. Please follow the options shown on the invoice request page.
    * Invoice type and tax rate: The issuing entity is Beijing Moonshot AI Technology Co., Ltd.; the service category is information technology services; the tax-inclusive rate is 6%.
  </Accordion>

  <Accordion title="Can I log in with an account password?">
    * Yes. After setting a password, you can log in with either your phone number and password or your account name and password. See [Account Password Settings](https://platform.kimi.ai/profile).
  </Accordion>

  <Accordion title="Can I change the phone number bound to my account?">
    * Yes. The target phone number must not have been registered on Kimi Open Platform or Kimi Assistant.
  </Accordion>

  <Accordion title="Can I delete my account?">
    * Account deletion is not currently supported.
  </Accordion>
</AccordionGroup>

## K3 Series Models

Source: https://platform.kimi.ai/docs/pricing/chat#k3-series-models
Path: /pricing/chat
Score: 0.7071

##### K3 Series Models

All K3 series models support a 1,048,576-token context window. **`kimi-k3.2-flash` isn't available on the Kimi API Platform yet. Please [contact sales](https://www.kimi.ai/contact-sales) for access.**

<DocTable
  className="doc-table-bordered"
  corner={{ top: "Model", bottom: "Name" }}
  groups={[
{ title: "Base tokens", span: 2 },
{ title: "Prompt caching", span: 3 },
]}
  columns={[
{ title: "Model", width: "25%" },
{ title: "Input", width: "15%" },
{ title: "Output", width: "15%" },
{ title: <Tooltip tip="Cached input is billed at this rate; each hit automatically refreshes the cache entry's TTL (time-to-live).">Cached Input</Tooltip>, width: "15%" },
{ title: <Tooltip tip="Writing a prompt prefix into the context cache with a 5-minute TTL (time-to-live); this is the default tier when no TTL is specified.">5m writes</Tooltip>, width: "15%" },
{ title: <Tooltip tip="Writing a prompt prefix into the context cache with a 1-hour TTL.">1h writes</Tooltip>, width: "15%" },
]}
  rows={[
[<a href="/guide/kimi-k3-2-flash-quickstart">kimi-k3.2-flash</a>, "$0.30 / MTok", "$1.20 / MTok", "$0.006 / MTok", "$0.30 / MTok", "$0.60 / MTok"],
[<a href="/guide/kimi-k3-1-pro-quickstart">kimi-k3.1-pro</a>, "$2.00 / MTok", "$10.00 / MTok", "$0.20 / MTok", "$2.00 / MTok", "$4.00 / MTok"],
[<a href="/guide/kimi-k3-1-pro-quickstart">kimi-k3.1-pro-highspeed</a>, "$4.00 / MTok", "$20.00 / MTok", "$0.20 / MTok", "$4.00 / MTok", "$8.00 / MTok"],
[<a href="/guide/kimi-k3-quickstart">kimi-k3</a>, "$3.00 / MTok", "$15.00 / MTok", "$0.30 / MTok", "$3.00 / MTok", "$6.00 / MTok"],
]}
/>

Note: The Kimi API **automatically enables** context caching billing for repeated request prefixes, with a default TTL (time-to-live) of 5m. For TTL settings and cost optimization tips, see [Best Practices for Context Caching](/guide/context-caching).

**[Batch API Inference](/pricing/batch)**: `kimi-k3.1-pro` and `kimi-k3` support batch inference for large-scale tasks that do not require real-time responses, billed at 60% of the standard price.

## Messages API

Source: https://platform.kimi.ai/docs/api/messages
Path: /api/messages
Score: 0.6439

Call Kimi models using an Anthropic Messages API compatible format. If you already use the Anthropic SDK, Claude Code, or similar tools, simply point the base URL at `https://api.moonshot.ai/anthropic` to call Kimi models directly.

<Accordion title="Context Caching (Cache Write)">
  Control context cache writes with the top-level `cache_control` field (only effective at the top level; `cache_control` markers inside the `messages` array are ignored):

  | Parameter            | Type             | Description                                                                                                                                |
  | -------------------- | ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
  | `cache_control`      | object           | Context cache write options, only effective when passed at the top level; when omitted, cache reads and writes use the `5m` TTL by default |
  | `cache_control.type` | `"ephemeral"`    | Cache type, fixed as `ephemeral`                                                                                                           |
  | `cache_control.ttl`  | `"5m"` \| `"1h"` | Lifetime of the written cache. Only `5m` and `1h` are supported (default `5m`); the two tiers are independent                              |

  * Pass top-level `cache_control`: write the request prefix to the cache with the given TTL.
  * Omit `cache_control`: cache reads and writes use the `5m` TTL by default; any cache writes are billed at the `5m` tier.

  ```json theme={null}
  {
      "model": "kimi-k3.1-pro",
      "cache_control": { "type": "ephemeral", "ttl": "1h" },
      "messages": [{"role": "user", "content": "Hello"}]
  }
  ```

  **Behavior**

  * The cache is isolated per organization (org); caches are never shared across organizations.
  * When a request with the same prefix hits the cache within its lifetime, the cache entry is refreshed with its original TTL. Cache hits are billed only at the cache read price, with no additional cache write charge.
  * Cache writes are billed by TTL; see [Pricing](/pricing/chat) for details.
  * Manual cache clearing is not supported; cached prefixes expire automatically after at least 5 minutes of inactivity.

  **Usage fields**

  | Field                                            | Description                                                               |
  | ------------------------------------------------ | ------------------------------------------------------------------------- |
  | `usage.input_tokens`                             | Input tokens neither read from the cache nor used to create a cache entry |
  | `usage.cache_read_input_tokens`                  | Input tokens read from the cache (cache read)                             |
  | `usage.cache_creation_input_tokens`              | Input tokens written to the cache when creating a new entry (cache write) |
  | `usage.cache_creation.ephemeral_5m_input_tokens` | Input tokens written to the `5m` tier                                     |
  | `usage.cache_creation.ephemeral_1h_input_tokens` | Input tokens written to the `1h` tier                                     |

  Total input = `input_tokens` + `cache_read_input_tokens` + `cache_creation_input_tokens`.

  <Note>
    `input_tokens` on this page differs from the Chat Completions / Responses API: in those APIs, `prompt_tokens` / `input_tokens` is always the total input, with cache reads and writes broken out in their respective details fields.
  </Note>

  <Note>
    For the mechanism behind automatic context caching, see the [Context Caching guide](/guide/context-caching).
  </Note>
</Accordion>

## October 2026

Source: https://platform.kimi.ai/docs/platform-changelog#october-2026
Path: /platform-changelog
Score: 0.633

<Update label="October 2026">
  ### 📦 Batch API now supports Kimi K3.1 Pro and Kimi K3

  The Batch API now supports the `kimi-k3.1-pro` and `kimi-k3` models (previously limited to `kimi-k2.7-code` and `kimi-k2.6`), available on both the CN and Global platforms. Batch inference is still priced at 60% of standard rates; batch jobs on `kimi-k3.1-pro` and `kimi-k3` are also charged Cache Write fees, and because batch requests are processed asynchronously and concurrently, cache hits are provided on a best-effort basis. See the [Batch API Guide](/guide/use-batch-api) and [BatchJob Pricing](/pricing/batch).
</Update>
