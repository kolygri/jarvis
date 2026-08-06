export type JarvisConfigValue = string | number | boolean | JarvisConfigValue[] | JarvisConfigObject;

export type JarvisConfigObject = { [key: string]: JarvisConfigValue };

export type JarvisOptions = {
  jarvisPathOverride?: string;
  baseUrl?: string;
  apiKey?: string;
  /**
   * Additional `--config key=value` overrides to pass to the Jarvis CLI.
   *
   * Provide a JSON object and the SDK will flatten it into dotted paths and
   * serialize values as TOML literals so they are compatible with the CLI's
   * `--config` parsing.
   */
  config?: JarvisConfigObject;
  /**
   * Environment variables passed to the Jarvis CLI process. When provided, the SDK
   * will not inherit variables from `process.env`.
   */
  env?: Record<string, string>;
};
