
void FUN_6f038eb0(uint param_1,undefined4 param_2)

{
  int iVar1;
  undefined4 uVar2;
  int iVar3;
  
  if (((DAT_6fbb82bc != 0) && (*(int *)(DAT_6fbb82bc + 8) != 0)) &&
     (iVar1 = FUN_6f037350(), iVar1 != 0)) {
    iVar3 = 0;
    if (*(int *)(iVar1 + 0xc) == 0x2b61676c) {
      iVar3 = iVar1;
    }
    if ((iVar3 != 0) && (*(int *)(iVar3 + 0x20) == 0)) {
      uVar2 = FUN_6f10a810();
      if (param_1 < 0x63702662) {
        if (param_1 != 0x63702661) {
          if (0x6070656f < param_1) {
            if (param_1 == 0x60706965) {
              FUN_6f038660(uVar2,param_2);
              return;
            }
            if (param_1 != 0x6072746c) {
              return;
            }
            FUN_6f038740(uVar2);
            return;
          }
          if (param_1 == 0x6070656f) {
            FUN_6f0387a0(uVar2,param_2);
            return;
          }
          if (param_1 != 0x6066636c) {
            if (param_1 != 0x606c6b6c) {
              return;
            }
            FUN_6f0388a0(uVar2,param_2);
            return;
          }
          FUN_6f038770(uVar2);
          return;
        }
      }
      else {
        if (param_1 < 0x63702679) {
          if (param_1 == 0x63702678) {
            FUN_6f0389a0();
            return;
          }
          if (param_1 < 0x6370266f) {
            return;
          }
          if (param_1 < 0x63702671) {
            FUN_6f038640();
            return;
          }
          if (param_1 != 0x63702677) {
            return;
          }
          FUN_6f038980();
          return;
        }
        if (param_1 != 0x706a7e65) {
          return;
        }
      }
      FUN_6f038620();
    }
  }
  return;
}

