
int FUN_6f23db90(int param_1,int param_2,int param_3,int param_4,int param_5)

{
  int iVar1;
  int iVar2;
  int in_ECX;
  int iVar3;
  uint uVar4;
  int *piVar5;
  int iVar6;
  int local_c;
  
  iVar2 = param_2;
  if (param_2 == 0) {
    return 0;
  }
  local_c = 0;
  if (param_3 != 0) {
    iVar1 = FUN_6f039860();
    local_c = ((iVar1 / (int)((-(uint)(1 < param_1 + 0xbU) & 0xfffffff7) + 10)) * param_2) / 100;
    if (param_5 != 0) {
      FUN_6f249140(param_1 + 0x10,local_c);
    }
  }
  iVar1 = param_2;
  if (param_4 != 0) {
    param_2 = 0;
    uVar4 = 0;
    piVar5 = (int *)(in_ECX + 0x1e4);
    iVar1 = iVar2;
    do {
      if (0xb < uVar4) break;
      if (uVar4 != *(byte *)(in_ECX + 0x30)) {
        if (param_1 == 1) {
          iVar3 = *piVar5;
        }
        else {
          if (param_1 != 2) goto LAB_6f23dca1;
          iVar3 = piVar5[0xd];
        }
        if ((iVar3 != 0) && (iVar3 = (iVar3 * iVar2) / 100, iVar3 != 0)) {
          FUN_6f1c3330(uVar4);
          iVar6 = iVar1;
          if (iVar3 < iVar1) {
            iVar6 = iVar3;
          }
          FUN_6f23db90(param_1,iVar6,1,0,0);
          param_2 = param_2 + iVar6;
          iVar1 = iVar1 - iVar6;
        }
      }
LAB_6f23dca1:
      piVar5 = piVar5 + 1;
      uVar4 = uVar4 + 1;
    } while (iVar1 != 0);
    iVar2 = FUN_6f039860();
    uVar4 = ((-(uint)(1 < param_1 + 0x11U) & 0xfffffff7) + 10) * param_2 + iVar2;
    if ((param_1 + 0x11U < 2) && (10000000 < uVar4)) {
      uVar4 = ~((int)uVar4 >> 0x1f) & 10000000;
    }
    FUN_6f039900(uVar4);
  }
  if (param_3 != 0) {
    iVar2 = iVar1;
    if (local_c < iVar1) {
      iVar2 = local_c;
    }
    iVar1 = iVar1 - iVar2;
  }
  if (iVar1 != 0) {
    if ((0 < iVar1) && (param_5 != 0)) {
      FUN_6f249140(param_1 + 0xe,iVar1);
    }
    iVar2 = FUN_6f039860();
    uVar4 = iVar1 + iVar2;
    if ((param_1 - 1U < 2) && (10000000 < uVar4)) {
      uVar4 = ~((int)uVar4 >> 0x1f) & 10000000;
    }
    FUN_6f039900(uVar4);
  }
  return iVar1;
}

