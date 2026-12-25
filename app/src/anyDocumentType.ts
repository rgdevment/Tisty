import { useEffect, useSyncExternalStore } from "react";
import { type DocumentTypes, documentTypes } from "./api/documentTypes";
import { PLUGINS } from "./featureFlags";

// Whether any plugin declares a type: Settings draws no section for none, and its search offers none either.
let any = false;
const listeners = new Set<() => void>();

export const anyDocumentType = (): boolean => any;

export const typesTold = (told: DocumentTypes): DocumentTypes => {
  const now = (told?.types ?? []).length > 0;
  if (now !== any) {
    any = now;
    for (const one of listeners) one();
  }
  return told;
};

const heard = (changed: () => void) => {
  listeners.add(changed);
  return () => void listeners.delete(changed);
};

export const useAnyDocumentType = (): boolean => {
  useEffect(() => {
    if (PLUGINS)
      void documentTypes()
        .then(typesTold)
        .catch(() => undefined);
  }, []);
  return useSyncExternalStore(heard, anyDocumentType, anyDocumentType);
};
