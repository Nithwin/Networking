# 🌍 HTTP: The Language of the Web

> "The browser is just a very fancy string builder."

We use the web every day. But what is it?
It's just text. Plain, ASCII text.

## ✉️ The Letter (The Request)
When you type `google.com` and hit enter, your browser sends this exact letter to Google's server:

```http
GET /search?q=cats HTTP/1.1
Host: google.com
User-Agent: Chrome/90.0
Accept: text/html
\r\n
```

Let's break it down:
1.  **The Verb (`GET`)**: "I want something." (Others: `POST` = I'm giving you data, `DELETE` = Remove it).
2.  **The Resource (`/search`)**: What file/page do I want?
3.  **The Version (`HTTP/1.1`)**: "I speak version 1.1". (HTTP/2 and HTTP/3 are binary, not text).
4.  **Headers**: Metadata. "I am Chrome", "I want HTML".
5.  **The Blank Line (`\r\n\r\n`)**: This is CRITICAL. It tells the server "I'm done with headers."

## 📦 The Package (The Response)
Google replies:

```http
HTTP/1.1 200 OK
Content-Type: text/html
Content-Length: 50

<html><body><h1>Cats are cool</h1></body></html>
```

1.  **Status Code (`200 OK`)**: "Success!"
    -   `2xx`: Good.
    -   `3xx`: Go somewhere else (Redirect).
    -   `4xx`: You messed up (404 Not Found).
    -   `5xx`: We messed up (Server Error).
2.  **Body**: The actual HTML.

## 🛠 Building a Server from Scratch
In our `Mini-HTTP` project, we don't use a library. We parse this string ourselves!

### The Challenge: Partial Reads
TCP is a stream. It doesn't guarantee you get the whole letter in one go.
You might get: `GET /ind` ...wait 10ms... `ex.html HTTP/1.1`.
A robust server must buffer the data until it sees the `\r\n\r\n`.

### The Challenge: Concurrency
If your server takes 100ms to generate the HTML, you can't block. While you generate, you should be accepting the next connection. This is why we use **Async Rust**.
