
void FUN_6f11b410(float *param_1,undefined4 param_2,undefined4 param_3,int param_4,
                 undefined4 param_5,undefined4 param_6,undefined4 param_7,int *param_8,
                 undefined4 param_9,undefined4 param_10)

{
  float fVar1;
  undefined4 uVar2;
  float fVar3;
  int iVar4;
  uint uVar5;
  undefined4 *puVar6;
  undefined4 *puVar7;
  undefined4 in_ECX;
  undefined4 in_EDX;
  int iVar8;
  
  FUN_6f107740();
  iVar8 = DAT_6fbc6740 * 0x2c;
  DAT_6fbc6740 = DAT_6fbc6740 + 1;
  if (param_4 == -1) {
    *(undefined4 *)(&DAT_6fbc6870 + iVar8) = param_7;
  }
  else {
    iVar4 = FUN_6f107730();
    fVar3 = DAT_6fb593f0;
    *(int *)(&DAT_6fbc6850 + iVar8) = iVar4;
    *(undefined4 *)(&DAT_6fbc6854 + iVar8) = *(undefined4 *)(*(int *)(iVar4 + 0x1c) + 0x68);
    *(undefined4 *)(&DAT_6fbc685c + iVar8) = param_5;
    *(int *)(&DAT_6fbc6858 + iVar8) = param_4;
    fVar1 = *param_1;
    if (fVar3 <= fVar1) {
      if (DAT_6fbb81d8 <= fVar1) {
        uVar5 = 3 - (fVar1 < DAT_6fb59418);
      }
      else {
        uVar5 = 0;
      }
    }
    else {
      uVar5 = 0;
    }
    *(uint *)(&DAT_6fbc6860 + iVar8) = (uVar5 & 0xffff) >> 1;
    *(undefined4 *)(&DAT_6fbc6864 + iVar8) = param_3;
    puVar6 = (undefined4 *)FUN_6f0527e0(&DAT_6fbc6854 + iVar8);
    puVar7 = (undefined4 *)FUN_6f0527e0(&DAT_6fbc6854 + iVar8);
    uVar2 = *puVar7;
    *(undefined4 *)(&DAT_6fbc686c + iVar8) = *puVar6;
    *(undefined4 *)(&DAT_6fbc6874 + iVar8) = param_7;
    *(undefined4 *)(&DAT_6fbc6868 + iVar8) = uVar2;
    *(code **)(&DAT_6fbc6870 + iVar8) = FUN_6f11b550;
    *(int **)(&DAT_6fbc6878 + iVar8) = param_8;
  }
  if (param_4 != -1) {
    param_8 = (int *)(&DAT_6fbc6850 + iVar8);
  }
  FUN_6f0f6940(in_ECX,in_EDX,param_9,param_1,param_2,param_6,*(undefined4 *)(&DAT_6fbc6870 + iVar8),
               param_8,param_10);
  DAT_6fbc6740 = DAT_6fbc6740 + -1;
  return;
}

