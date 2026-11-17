
undefined4
FUN_6f0f6940(float *param_1,float *param_2,undefined4 param_3,float *param_4,undefined4 param_5,
            int param_6,code *param_7,undefined4 param_8,int param_9)

{
  short sVar1;
  int iVar2;
  float *pfVar3;
  float *pfVar4;
  int in_ECX;
  float fVar5;
  float fVar6;
  undefined4 *puVar7;
  int local_30;
  int local_2c;
  float local_28;
  float local_24;
  float local_20;
  float local_1c;
  undefined4 local_18;
  int local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b7368;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_18 = *(undefined4 *)(in_ECX + 0xd4);
  *(undefined4 *)(in_ECX + 0xd4) = 1;
  local_8 = 0;
  fVar5 = *param_4;
  if (DAT_6fb593f0 <= fVar5) {
    if (DAT_6fbb81d8 <= fVar5) {
      sVar1 = 3 - (ushort)(fVar5 < DAT_6fb59418);
    }
    else {
      sVar1 = 1;
    }
  }
  else {
    sVar1 = 0;
  }
  local_14 = in_ECX;
  if ((param_2[2] < *param_2 || param_2[2] == *param_2) ||
     (param_2[3] < param_2[1] || param_2[3] == param_2[1])) {
    local_20 = param_2[1];
    local_1c = *param_2;
    iVar2 = FUN_6f0f5ad0(&local_20,param_5,sVar1);
    if ((iVar2 != 0) && ((param_7 == (code *)0x0 || (iVar2 = (*param_7)(), iVar2 != 0)))) {
      *param_1 = local_20;
      param_1[1] = local_1c;
      goto LAB_6f0f6bac;
    }
    param_6 = param_6 + -1;
  }
  FUN_6f041c60(&local_30,param_2);
  local_20 = 0.0;
  local_1c = 0.0;
  fVar5 = local_28;
  fVar6 = local_24;
  while( true ) {
    if (param_6 == 0) {
      *(undefined4 *)(local_14 + 0xd4) = local_18;
      ExceptionList = local_10;
      return 0;
    }
    local_30 = local_30 + -1;
    local_2c = local_2c + -1;
    fVar5 = (float)((int)fVar5 + 1);
    fVar6 = (float)((int)fVar6 + 1);
    param_6 = param_6 + -1;
    local_28 = fVar5;
    local_24 = fVar6;
    switch(param_3) {
    case 0:
      iVar2 = FUN_6f0f77d0(&local_30,&local_20,param_5,sVar1,param_7,param_8);
      break;
    case 1:
      iVar2 = FUN_6f0f7980(&local_30,&local_20,param_5,sVar1,param_7,param_8);
      break;
    case 2:
      iVar2 = FUN_6f0f7ce0(&local_30,&local_20,param_5,sVar1,param_7,param_8);
      break;
    case 3:
      iVar2 = FUN_6f0f7b30(&local_30,&local_20,param_5,sVar1,param_7,param_8);
      break;
    default:
      goto switchD_6f0f6a8a_default;
    }
    if (iVar2 != 0) break;
switchD_6f0f6a8a_default:
  }
  if (param_9 == 0) {
    puVar7 = &DAT_6fb593ec;
    FUN_6f053b90(&DAT_6fb593ec);
    pfVar3 = (float *)FUN_6f0529d0(puVar7);
    puVar7 = &DAT_6fb593ec;
    FUN_6f053b90(&DAT_6fb593ec);
    pfVar4 = (float *)FUN_6f0529d0(puVar7);
    *param_1 = *pfVar4;
    param_1[1] = *pfVar3;
  }
  else {
    FUN_6f053b90();
    FUN_6f053b90();
    *param_1 = local_28;
    param_1[1] = local_24;
  }
LAB_6f0f6bac:
  *(undefined4 *)(local_14 + 0xd4) = local_18;
  ExceptionList = local_10;
  return 1;
}

