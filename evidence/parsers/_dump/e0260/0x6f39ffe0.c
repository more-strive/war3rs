
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined4 FUN_6f39ffe0(int param_1)

{
  uint uVar1;
  undefined4 uVar2;
  
  uVar1 = *(uint *)(param_1 + 8);
  if (uVar1 < 0x40060065) {
    if (uVar1 == 0x40060064) {
      uVar2 = FUN_6f3a1de0(param_1);
      return uVar2;
    }
    switch(uVar1) {
    case 0:
      uVar2 = FUN_6f39f270();
      return uVar2;
    case 1:
      uVar2 = FUN_6f3a5a10();
      return uVar2;
    case 2:
      uVar2 = FUN_6f39ef30();
      return uVar2;
    case 3:
      uVar2 = FUN_6f3a4a10();
      return uVar2;
    case 4:
      uVar2 = FUN_6f39f300();
      return uVar2;
    case 5:
      uVar2 = FUN_6f3a53a0();
      return uVar2;
    case 6:
      uVar2 = FUN_6f39f880();
      return uVar2;
    case 7:
      FUN_6f39f510(param_1);
      return 1;
    case 8:
      FUN_6f3a0d10(param_1);
      return 1;
    case 9:
      FUN_6f30fa20(*(undefined4 *)(param_1 + 0x10));
      FUN_6f7c0c20(0);
      FUN_6f09dd80();
      _DAT_6fb662e8 = _DAT_6fb662e8 | 1;
      return 1;
    case 10:
      FUN_6f392bf0();
      break;
    case 0xb:
      FUN_6f393060();
      return 1;
    case 0xc:
      uVar2 = FUN_6f3a5b20();
      return uVar2;
    case 0xd:
      uVar2 = FUN_6f39f920();
      return uVar2;
    case 0xe:
      uVar2 = FUN_6f3a71b0();
      return uVar2;
    case 0xf:
      FUN_6f09cca0(1,0,0);
      return 1;
    }
  }
  return 1;
}

