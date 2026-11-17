
int FUN_6f03c3b0(undefined4 param_1,int param_2,int param_3,int param_4,int param_5,int param_6,
                int *param_7,undefined4 param_8)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int iVar4;
  uint uVar5;
  undefined8 *in_EDX;
  int iVar6;
  int iVar7;
  undefined4 local_48;
  undefined4 local_44;
  undefined4 local_40;
  undefined4 local_3c;
  uint local_38;
  uint local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined8 *local_20;
  int local_1c;
  undefined4 local_18;
  uint local_14;
  uint local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  local_c = DAT_6fbc5fb0;
  local_20 = in_EDX;
  local_1c = FUN_6f107730();
  local_8 = *(undefined4 *)(*(int *)(local_1c + 0x1c) + 0x68);
  local_18 = *(undefined4 *)(*(int *)(local_1c + 0x1c) + 100);
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_10 = ~((int)(local_10 + 0xfd000000 ^ local_10) >> 0x1f) & local_10 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_38 = ~((int)(local_14 + 0xfd000000 ^ local_14) >> 0x1f) & local_14 + 0xfd800000;
  local_34 = local_10;
  local_14 = local_38;
  puVar2 = (undefined4 *)FUN_6f0527e0(&local_8);
  puVar3 = (undefined4 *)FUN_6f0527e0(&local_8);
  local_48 = *puVar3;
  local_44 = *puVar2;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_10 = ~((int)(local_10 + 0xfd000000 ^ local_10) >> 0x1f) & local_10 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_38 = ~((int)(local_14 + 0xfd000000 ^ local_14) >> 0x1f) & local_14 + 0xfd800000;
  local_34 = local_10;
  local_14 = local_38;
  puVar2 = (undefined4 *)FUN_6f0527e0(&local_8);
  puVar3 = (undefined4 *)FUN_6f0527e0(&local_8);
  local_40 = *puVar3;
  local_3c = *puVar2;
  iVar4 = DAT_6fbe40a8;
  iVar6 = param_4;
  while (iVar7 = param_6, iVar6 != 0) {
    local_14 = *(uint *)(param_3 + -4 + iVar6 * 4);
    iVar6 = iVar6 + -1;
    if (local_14 != 0) {
      uVar5 = *(uint *)(local_14 + 8);
      if ((int)uVar5 < 0) {
        if ((*(uint *)(iVar4 + 0x3c) <= (uVar5 & 0x7fffffff)) ||
           (*(int *)(*(int *)(iVar4 + 0x2c) + uVar5 * 8) != -2)) goto LAB_6f03c53e;
LAB_6f03c72e:
        if ((int)uVar5 < 0) {
          iVar1 = *(int *)(*(int *)(iVar4 + 0x2c) + 4 + uVar5 * 8);
          iVar7 = 0;
          if (*(int *)(iVar1 + 0x18) == *(int *)(local_14 + 0xc)) {
            iVar7 = iVar1;
          }
        }
        else {
          iVar1 = *(int *)(*(int *)(iVar4 + 0xc) + 4 + uVar5 * 8);
          iVar7 = 0;
          if (*(int *)(iVar1 + 0x18) == *(int *)(local_14 + 0xc)) {
            iVar7 = iVar1;
          }
        }
      }
      else {
        if ((uVar5 < *(uint *)(iVar4 + 0x1c)) && (*(int *)(*(int *)(iVar4 + 0xc) + uVar5 * 8) == -2)
           ) goto LAB_6f03c72e;
LAB_6f03c53e:
        iVar7 = 0;
      }
      if (*(int *)(iVar7 + 0x98) != 0) {
        FUN_6f109ab0(*(int *)(iVar7 + 0x98) + 0x1c,1);
        iVar4 = DAT_6fbe40a8;
      }
    }
  }
  while (iVar7 != 0) {
    iVar4 = iVar7 * 4;
    iVar7 = iVar7 + -1;
    if ((*(int *)(param_5 + -4 + iVar4) != 0) && (iVar4 = FUN_6f046b80(), iVar4 != 0)) {
      FUN_6f109ab0(iVar4 + 0x1c,1);
    }
  }
  local_2c = 0;
  local_30 = 0;
  iVar4 = 0x80;
  if (param_2 != 0) {
    iVar4 = param_2;
  }
  iVar6 = FUN_6f10ef30(param_8,&local_48,&local_40,iVar4,param_1,&local_30,1);
  iVar4 = DAT_6fbe40a8;
  do {
    do {
      if (param_4 == 0) {
        while (param_6 != 0) {
          iVar4 = param_6 * 4;
          param_6 = param_6 + -1;
          if ((*(int *)(param_5 + -4 + iVar4) != 0) && (iVar4 = FUN_6f046b80(), iVar4 != 0)) {
            FUN_6f109ab0(iVar4 + 0x1c,0);
          }
        }
        if (param_7 != (int *)0x0) {
          if (iVar6 == -1) {
            FUN_6f0527e0(&local_18);
            FUN_6f0529d0(DAT_6fbb82bc + 0x6c);
            *param_7 = param_5;
            FUN_6f0527e0(&local_18);
            FUN_6f0529d0(DAT_6fbb82bc + 0x70);
            param_7[1] = param_5;
            return -1;
          }
          *(undefined8 *)param_7 = *local_20;
          param_7[2] = *(int *)(local_20 + 1);
        }
        return iVar6;
      }
      param_4 = param_4 + -1;
      iVar7 = *(int *)(param_3 + param_4 * 4);
    } while (iVar7 == 0);
    uVar5 = *(uint *)(iVar7 + 8);
    if ((int)uVar5 < 0) {
      if ((*(uint *)(iVar4 + 0x3c) <= (uVar5 & 0x7fffffff)) ||
         (*(int *)(*(int *)(iVar4 + 0x2c) + uVar5 * 8) != -2)) goto LAB_6f03c613;
LAB_6f03c783:
      if ((int)uVar5 < 0) {
        iVar4 = *(int *)(iVar4 + 0x2c);
        uVar5 = uVar5 & 0x7fffffff;
      }
      else {
        iVar4 = *(int *)(iVar4 + 0xc);
      }
      iVar1 = *(int *)(iVar4 + 4 + uVar5 * 8);
      iVar7 = 0;
      iVar4 = DAT_6fbe40a8;
      if (*(int *)(iVar1 + 0x18) == *(int *)(*(int *)(param_3 + param_4 * 4) + 0xc)) {
        iVar7 = iVar1;
      }
    }
    else {
      if ((uVar5 < *(uint *)(iVar4 + 0x1c)) && (*(int *)(*(int *)(iVar4 + 0xc) + uVar5 * 8) == -2))
      goto LAB_6f03c783;
LAB_6f03c613:
      iVar7 = 0;
    }
    if (*(int *)(iVar7 + 0x98) != 0) {
      FUN_6f109ab0(*(int *)(iVar7 + 0x98) + 0x1c,0);
      iVar4 = DAT_6fbe40a8;
    }
  } while( true );
}

