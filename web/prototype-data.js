import { sampleDeck } from "./sample.js";

export const PROVIDER_MODEL_PLACEHOLDERS = {
  openai: "e.g. gpt-4.1",
  anthropic: "e.g. claude-sonnet-4-5",
  gemini: "e.g. gemini-2.5-flash",
  local: "e.g. qwen2.5:14b",
};

export const BUILTIN_DECK_STYLES = [
  {
    id: "alpine",
    name: "Alpine",
    subtitle: "Forest green & lime",
    isCustom: false,
    useCoverPhoto: true,
    tokens: {
      bg: "#15201b",
      bgAccent: "#2a4835",
      surface: "#23342a",
      ink: "#f4f8eb",
      body: "#d5e0d4",
      accent: "#ddf792",
      headingFont: "sans",
    },
  },
  {
    id: "editorial",
    name: "Editorial",
    subtitle: "Warm paper & serif",
    isCustom: false,
    useCoverPhoto: false,
    tokens: {
      bg: "#f6ead2",
      bgAccent: "#dfcaa0",
      surface: "#ecdec0",
      ink: "#39281e",
      body: "#4e3a2e",
      accent: "#704427",
      headingFont: "serif",
    },
  },
  {
    id: "midnight",
    name: "Midnight",
    subtitle: "Deep indigo & blue",
    isCustom: false,
    useCoverPhoto: false,
    tokens: {
      bg: "#10172c",
      bgAccent: "#2b51a0",
      surface: "#192647",
      ink: "#f4f8eb",
      body: "#d4e5ff",
      accent: "#add7ff",
      headingFont: "sans",
    },
  },
];

export function getAllDeckStyles(customStyles = []) {
  return [
    ...BUILTIN_DECK_STYLES,
    ...(Array.isArray(customStyles) ? customStyles.map((style) => ({ ...style, isCustom: true })) : []),
  ];
}

export function resolveDeckStyle(styleId, customStyles = []) {
  const all = getAllDeckStyles(customStyles);
  return all.find((style) => style.id === styleId) ?? BUILTIN_DECK_STYLES[0];
}

export function headingFontFamily(font) {
  if (font === "serif") return "Georgia, 'Times New Roman', serif";
  if (font === "mono") return "'Cascadia Code', Consolas, monospace";
  return "'Segoe UI', system-ui, sans-serif";
}

export const DEFAULT_SETTINGS = {
  uiTheme: "light",
  provider: "openai",
  model: "gpt-4.1",
  apiKey: "",
  outputFolder: "C:\\Users\\Documents\\Powerplay",
  defaultTheme: "alpine",
  autoVersion: true,
  ollamaUrl: "http://127.0.0.1:11434",
  customStyles: [],
};

export const THEME_LABELS = {
  alpine: "Alpine · forest green",
  editorial: "Editorial · warm paper",
  midnight: "Midnight · electric blue",
};

export function createSeedProjects() {
  const sampleV1 = {
    schemaVersion: 1,
    title: "The next market",
    theme: "alpine",
    slides: [
      {
        layout: "cover",
        title: "The next market",
        kicker: "Expansion strategy · Draft",
        body: "Initial notes for testing demand in a single regional market before scaling.",
      },
      {
        layout: "statement",
        title: "Validate demand early",
        kicker: "The opportunity",
        body: "Interview target buyers to narrow our ideal customer profile before committing launch spend.",
      },
      {
        layout: "statement",
        title: "Next steps",
        kicker: "Action plan",
        body: "Shortlist two distribution partners and define paid pilot criteria.",
      },
    ],
  };

  const sampleV2 = {
    ...sampleDeck,
    theme: "alpine",
  };

  const launchV1 = {
    schemaVersion: 1,
    title: "Q3 Product Launch",
    theme: "editorial",
    slides: [
      {
        layout: "cover",
        title: "Q3 Product Launch",
        kicker: "Executive briefing",
        body: "Positioning, rollout milestones, and launch readiness across web and desktop.",
      },
      {
        layout: "statement",
        title: "Focus on one core workflow",
        kicker: "Positioning",
        body: "Lead with brief-to-deck speed and offline HTML portability rather than a long feature checklist.",
      },
      {
        layout: "statement",
        title: "Launch week checkpoints",
        kicker: "Readiness",
        body: "Finalize release notes, customer case studies, and interactive demo links by Tuesday.",
      },
    ],
  };

  const launchV2 = {
    schemaVersion: 1,
    title: "Q3 Product Launch",
    theme: "editorial",
    slides: [
      {
        layout: "cover",
        title: "Q3 Product Launch",
        kicker: "Executive briefing",
        body: "A focused go-to-market plan uniting product narrative, design proof, and partner distribution.",
      },
      {
        layout: "statement",
        title: "One story, three proof points",
        kicker: "Narrative",
        body: "Show teams moving from rough notes to an interactive, offline-ready presentation in under five minutes.",
      },
      {
        layout: "steps",
        title: "Three-week rollout",
        kicker: "Launch plan",
        items: [
          { title: "Week 1 · Preview", body: "Share early access with 25 design partners and capture live decks." },
          { title: "Week 2 · Public release", body: "Publish the announcement film, interactive samples, and docs." },
          { title: "Week 3 · Follow-through", body: "Host live teardowns and track activation from exported decks." },
        ],
      },
      {
        layout: "statement",
        title: "Ready for Thursday sign-off",
        kicker: "Decision needed",
        body: "Approve the editorial launch kit and lock partner spotlight quotes by end of week.",
      },
    ],
  };

  const reliabilityV1 = {
    schemaVersion: 1,
    title: "Platform Reliability Review",
    theme: "midnight",
    slides: [
      {
        layout: "cover",
        title: "Platform Reliability Review",
        kicker: "Engineering quarterly",
        body: "Availability trends, incident themes, and resilience priorities for the next quarter.",
      },
      {
        layout: "statement",
        title: "99.96% uptime across core APIs",
        kicker: "Quarter in review",
        body: "Median latency fell 18% after connection pooling updates, with zero Sev-1 data incidents.",
      },
      {
        layout: "steps",
        title: "Q4 resilience roadmap",
        kicker: "Priorities",
        items: [
          { title: "Isolate", body: "Separate background export queues from interactive workspace traffic." },
          { title: "Observe", body: "Add synthetic probes for end-to-end rendering and export latency." },
          { title: "Rehearse", body: "Run monthly failover drills with automated rollback verification." },
        ],
      },
    ],
  };

  return [
    {
      id: "proj-next-market",
      title: "The next market",
      audience: "Leadership team",
      theme: "alpine",
      isSample: true,
      updatedAt: "Today, 2:14 PM",
      outputs: [
        {
          id: "out-nm-2",
          number: 2,
          label: "Version 2",
          createdAt: "Today, 2:14 PM",
          summary: "Added the 90-day pilot steps slide and sharpened the launch partner call to action.",
          deck: sampleV2,
          isSample: true,
        },
        {
          id: "out-nm-1",
          number: 1,
          label: "Version 1",
          createdAt: "Today, 1:48 PM",
          summary: "Initial 3-slide Alpine outline from the expansion brief.",
          deck: sampleV1,
          isSample: false,
        },
      ],
      references: [
        {
          id: "ref-nm-1",
          name: "market-interviews.md",
          size: 4280,
          type: "text/markdown",
          addedAt: "Today, 1:42 PM",
          preview: "# Buyer interviews (12 calls)\n\n- 9 of 12 buyers prefer a paid 90-day pilot before committing to an annual contract.\n- Local partner co-selling cuts onboarding friction in half.\n- Key decision metrics: retention at day 60 and acquisition cost per team.",
        },
        {
          id: "ref-nm-2",
          name: "pilot-budget.csv",
          size: 1640,
          type: "text/csv",
          addedAt: "Today, 1:44 PM",
          preview: "phase,duration_days,budget_usd,owner\nDiscover,30,12000,Product Research\nPilot,45,28000,Partner Ops\nDecide,15,5000,Finance & GTM",
        },
      ],
      messages: [
        {
          id: "msg-nm-1",
          role: "user",
          text: "Create an expansion strategy presentation for leadership called 'The next market'. Focus on validating demand before scaling, using our interview notes.",
          timestamp: "1:47 PM",
        },
        {
          id: "msg-nm-2",
          role: "assistant",
          text: "I drafted a 3-slide Alpine presentation covering the expansion thesis, early demand validation, and immediate partner next steps.",
          timestamp: "1:48 PM",
          outputId: "out-nm-1",
        },
        {
          id: "msg-nm-3",
          role: "user",
          text: "Turn the approach into a structured 90-day pilot with Discover, Pilot, and Decide steps, and close on choosing one launch partner.",
          timestamp: "2:13 PM",
        },
        {
          id: "msg-nm-4",
          role: "assistant",
          text: "Updated the deck with a 3-column 90-day pilot slide and a sharper closing slide focused on signing one launch partner with clear success criteria.",
          timestamp: "2:14 PM",
          outputId: "out-nm-2",
        },
      ],
    },
    {
      id: "proj-q3-launch",
      title: "Q3 Product Launch",
      audience: "Executive & GTM",
      theme: "editorial",
      isSample: false,
      updatedAt: "Yesterday",
      outputs: [
        {
          id: "out-q3-2",
          number: 2,
          label: "Version 2",
          createdAt: "Yesterday, 5:20 PM",
          summary: "Expanded rollout into a 3-week launch plan with Editorial warm paper styling.",
          deck: launchV2,
          isSample: false,
        },
        {
          id: "out-q3-1",
          number: 1,
          label: "Version 1",
          createdAt: "Yesterday, 4:05 PM",
          summary: "First editorial draft outlining positioning and launch readiness.",
          deck: launchV1,
          isSample: false,
        },
      ],
      references: [
        {
          id: "ref-q3-1",
          name: "launch-brief.md",
          size: 3120,
          type: "text/markdown",
          addedAt: "Yesterday, 3:55 PM",
          preview: "# Q3 Product Launch Brief\n\nGoal: Present our positioning and 3-week rollout plan for executive sign-off.\nCore proof point: Brief to offline HTML presentation in minutes.",
        },
      ],
      messages: [
        {
          id: "msg-q3-1",
          role: "user",
          text: "Draft an Editorial warm-paper deck for the Q3 Product Launch executive briefing.",
          timestamp: "Yesterday",
        },
        {
          id: "msg-q3-2",
          role: "assistant",
          text: "Created Version 1 in the Editorial style with cover, positioning, and readiness checkpoints.",
          timestamp: "Yesterday",
          outputId: "out-q3-1",
        },
        {
          id: "msg-q3-3",
          role: "user",
          text: "Add a three-week rollout breakdown and end with a clear sign-off ask for Thursday.",
          timestamp: "Yesterday",
        },
        {
          id: "msg-q3-4",
          role: "assistant",
          text: "Generated Version 2 with a 3-week rollout steps slide and an executive sign-off closing slide.",
          timestamp: "Yesterday",
          outputId: "out-q3-2",
        },
      ],
    },
    {
      id: "proj-reliability",
      title: "Platform Reliability Review",
      audience: "Engineering leadership",
      theme: "midnight",
      isSample: false,
      updatedAt: "2 days ago",
      outputs: [
        {
          id: "out-rel-1",
          number: 1,
          label: "Version 1",
          createdAt: "2 days ago",
          summary: "Midnight theme engineering review with uptime highlights and Q4 priorities.",
          deck: reliabilityV1,
          isSample: false,
        },
      ],
      references: [
        {
          id: "ref-rel-1",
          name: "sla-metrics.md",
          size: 2050,
          type: "text/markdown",
          addedAt: "2 days ago",
          preview: "# Q3 Reliability Summary\n\n- Core API availability: 99.96%\n- P50 latency: -18% QoQ\n- Sev-1 data incidents: 0",
        },
      ],
      messages: [
        {
          id: "msg-rel-1",
          role: "user",
          text: "Build a Midnight-themed quarterly engineering reliability review highlighting 99.96% uptime and our Q4 roadmap.",
          timestamp: "2 days ago",
        },
        {
          id: "msg-rel-2",
          role: "assistant",
          text: "Created Version 1 in Midnight electric blue with the quarterly headline metric and a 3-pillar Q4 resilience roadmap.",
          timestamp: "2 days ago",
          outputId: "out-rel-1",
        },
      ],
    },
  ];
}

function detectThemeOverride(prompt, fallbackTheme) {
  const lower = prompt.toLowerCase();
  if (/\beditorial\b|\bwarm paper\b|\bserif\b/.test(lower)) return "editorial";
  if (/\bmidnight\b|\belectric blue\b|\bdark blue\b/.test(lower)) return "midnight";
  if (/\balpine\b|\bforest green\b/.test(lower)) return "alpine";
  return fallbackTheme || "alpine";
}

function trimSentence(text, maxLength) {
  const cleaned = text.replace(/\s+/g, " ").trim();
  if (cleaned.length <= maxLength) return cleaned;
  return `${cleaned.slice(0, maxLength - 1).trimEnd()}…`;
}

export function generateVersionFromPrompt({ project, prompt, theme, customStyle = null }) {
  const resolvedTheme = customStyle ? theme : detectThemeOverride(prompt, theme || project.theme);
  const nextNumber = project.outputs.reduce((max, item) => Math.max(max, item.number), 0) + 1;
  const lines = prompt
    .split(/\r?\n/)
    .map((line) => line.replace(/^[-*•\d.)\s]+/, "").trim())
    .filter(Boolean);

  const latestDeck = project.outputs[0]?.deck;
  const referenceNote = project.references.length > 0
    ? `Grounded in ${project.references.slice(0, 2).map((ref) => ref.name).join(" and ")}${project.references.length > 2 ? ` +${project.references.length - 2} more` : ""}.`
    : "Structured from the active project conversation.";

  const slides = [];
  slides.push({
    layout: "cover",
    title: project.title,
    kicker: project.audience || `Version ${nextNumber}`,
    body: trimSentence(lines[0] || latestDeck?.slides?.[0]?.body || "Generated from your presentation chat.", 160),
  });

  if (lines.length >= 2) {
    lines.slice(0, 5).forEach((line, index) => {
      slides.push({
        layout: "statement",
        kicker: `Point ${index + 1}`,
        title: trimSentence(line, 68),
        body: index === 0 ? referenceNote : `Key talking point refined for ${project.audience || "your audience"}.`,
      });
    });
  } else {
    const focus = trimSentence(prompt, 72);
    slides.push({
      layout: "statement",
      kicker: "Core direction",
      title: focus.length > 10 ? focus : "Focused narrative update",
      body: referenceNote,
    });
    slides.push({
      layout: "steps",
      kicker: "Execution plan",
      title: "Three-stage delivery",
      items: [
        { title: "Align", body: "Confirm key message, audience priorities, and reference data." },
        { title: "Build", body: `Refine slide copy and visuals in the ${resolvedTheme} theme.` },
        { title: "Share", body: "Present fullscreen or export an offline HTML version folder." },
      ],
    });
    slides.push({
      layout: "statement",
      kicker: "Next step",
      title: "Review and finalize",
      body: "Inspect each slide in the viewer or send another prompt in Chat to iterate further.",
    });
  }

  const deck = {
    schemaVersion: 1,
    title: project.title,
    theme: resolvedTheme,
    ...(customStyle ? { customStyle } : {}),
    slides,
  };

  const now = new Date().toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  const output = {
    id: `out-${Date.now()}-${nextNumber}`,
    number: nextNumber,
    label: `Version ${nextNumber}`,
    createdAt: `Today, ${now}`,
    summary: `Generated ${slides.length} slides in ${resolvedTheme} style from your latest prompt.`,
    deck,
    isSample: false,
  };

  const replyText = `Created ${output.label} (${slides.length} slides, ${resolvedTheme} theme)${
    project.references.length ? ` with ${project.references.length} project reference${project.references.length === 1 ? "" : "s"} in context` : ""
  }. Open it below or from Outputs in the project panel.`;

  return { output, replyText, theme: resolvedTheme, timestamp: now };
}

export function formatFileSize(bytes) {
  if (!Number.isFinite(bytes) || bytes < 1024) return `${bytes || 0} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
