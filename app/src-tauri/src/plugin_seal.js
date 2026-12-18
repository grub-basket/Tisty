;(() => {
  // Only a plugin's frame, and any frame it makes, has an opaque origin: the app's own pages keep theirs.
  if (self.origin !== 'null') return
  const sealed = [
    'RTCPeerConnection',
    'webkitRTCPeerConnection',
    'RTCDataChannel',
    'RTCIceTransport',
    'RTCDtlsTransport',
    'RTCSctpTransport',
    'RTCRtpSender',
    'RTCRtpReceiver',
    'RTCRtpTransceiver',
    'RTCIceCandidate',
    'RTCSessionDescription',
    'RTCCertificate',
    'RTCDTMFSender',
    'RTCStatsReport',
    'RTCEncodedAudioFrame',
    'RTCEncodedVideoFrame',
    'RTCRtpScriptTransform',
    'RTCError',
    'RTCErrorEvent',
    'RTCPeerConnectionIceEvent',
    'RTCPeerConnectionIceErrorEvent',
    'RTCDataChannelEvent',
    'RTCTrackEvent',
    'RTCDTMFToneChangeEvent',
  ]
  for (const name of sealed) {
    try {
      delete self[name]
      Object.defineProperty(self, name, { value: undefined, writable: false, configurable: false })
    } catch {}
  }
})()
