// A link shared to Prism or opened with it (Android share sheet / VIEW intent) is handed
// over by the shell; AddUrlWindow picks it up when it opens.
let shared: string | null = null;

export function setSharedUrl(url: string) {
  shared = url;
}

export function takeSharedUrl(): string | null {
  const url = shared;
  shared = null;
  return url;
}
