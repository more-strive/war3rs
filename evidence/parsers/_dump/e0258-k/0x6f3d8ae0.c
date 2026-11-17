
void FUN_6f3d8ae0(int param_1,float param_2)

{
  int iVar1;
  undefined4 *puVar2;
  float *pfVar3;
  int *in_ECX;
  float10 fVar4;
  float fVar5;
  float fVar6;
  float fVar7;
  undefined1 local_50 [12];
  undefined4 local_44;
  undefined4 local_40;
  float local_3c;
  float local_38;
  float local_34;
  float local_30;
  float local_2c;
  undefined1 local_28 [32];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  iVar1 = (**(code **)(*in_ECX + 0x100))(0,4);
  if (iVar1 != 0) {
    iVar1 = FUN_6f635190();
    if (iVar1 == 0) {
      iVar1 = FUN_6f3597c0();
      if (iVar1 != 0) {
        Ordinal_578(local_28,0x20,&DAT_6f9a2f18);
        puVar2 = (undefined4 *)FUN_6f669be0(local_50,1,0xffffffff,0);
        local_3c = (float)puVar2[2] + param_2;
        local_40 = puVar2[1];
        local_44 = *puVar2;
        if (param_1 == 0) {
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_2c = (float)fVar4;
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_38 = (float)fVar4;
          FUN_6f02a1f0("GoldTextVelocity",0);
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_34 = (float)fVar4;
          FUN_6f02a260("GoldTextColor",0);
          pfVar3 = &local_30;
          fVar5 = local_34;
          fVar6 = local_38;
          fVar7 = local_2c;
        }
        else {
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_30 = (float)fVar4;
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_34 = (float)fVar4;
          FUN_6f02a1f0("LumberTextVelocity",0);
          fVar4 = (float10)FUN_6f02a2f0(0);
          local_38 = (float)fVar4;
          FUN_6f02a260("LumberTextColor",0);
          pfVar3 = &local_2c;
          fVar5 = local_38;
          fVar6 = local_34;
          fVar7 = local_30;
        }
        FUN_6f35a180(pfVar3,fVar5,local_50,fVar6,fVar7,1);
      }
    }
  }
  FUN_6f771125();
  return;
}

