import { UmiPlugin } from '@trezoaplex-foundation/umi';
import {
  createMplAccountCompressionProgram,
  createMplNoopProgram,
} from './generated';

export const tplAccountCompression = (): UmiPlugin => ({
  install(umi) {
    umi.programs.add(createMplAccountCompressionProgram(), false);
    umi.programs.add(createMplNoopProgram(), false);
  },
});
