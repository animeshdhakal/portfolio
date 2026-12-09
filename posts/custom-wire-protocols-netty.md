# Designing Custom Binary Wire Protocols with Netty

When building **SocketIoT**, relying on raw JSON over TCP quickly hits practical bottlenecks: repetitive field names inflate packet size on constrained microcontrollers, and naive string splitting breaks as soon as a single frame spans multiple TCP segments.

Moving to a compact binary wire protocol solves both problems, provided the framing layer handles stream boundaries cleanly.

## Why TCP Needs Explicit Framing

TCP is a byte stream, not a message stream. A single `write()` on an ESP32 client can arrive at the broker as two separate `ByteBuf` chunks—or two back-to-back messages can coalesce into one read event.

In Netty, a deterministic frame layout prevents partial-read bugs before application logic ever runs:

```text
+----------+---------+----------+------------------+
| Magic 2B | Type 1B | Len 2B   | Payload (N B)    |
+----------+---------+----------+------------------+
```

- **Magic bytes** quickly reject malformed traffic or stray TLS probes.
- **Message type** routes packets (`CONNECT`, `PUBLISH`, `ACK`, `PING`) without parsing the body.
- **Unsigned 16-bit length** tells `LengthFieldBasedFrameDecoder` the exact frame boundary.

## Decoder Pipeline in Netty

Using Netty's built-in framing decoder keeps state machines out of business handlers:

```java
pipeline.addLast("frameDecoder",
    new LengthFieldBasedFrameDecoder(65535, 3, 2, 0, 0));
pipeline.addLast("packetDecoder", new WirePacketDecoder());
pipeline.addLast("brokerHandler", new BrokerChannelHandler());
```

Because `LengthFieldBasedFrameDecoder` buffers incomplete frames automatically and slices out complete packets, `WirePacketDecoder` always receives one exact frame per invocation.

> Keep the wire header fixed-size whenever possible. Fixed offsets make zero-copy inspection trivial and reduce allocations on the hot path.

## Takeaways

- Separate **transport framing** from **payload serialization** so either layer can evolve independently.
- Enforce a strict maximum frame length early to protect broker memory under noisy or adversarial clients.
- Mirror the exact same frame struct in both Java (broker) and C/C++ (embedded firmware) tests to catch endianness mismatches immediately.
