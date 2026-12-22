export interface NoticeOpens {
  readonly kind: "task" | "doc" | "view";
  readonly id: string;
}

export interface Notice {
  readonly text: string;
  readonly open?: NoticeOpens;
}

export interface NoticeMethods {
  "notices.show": { args: Notice; value: { shown: boolean } };
}
